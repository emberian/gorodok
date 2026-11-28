//! From a clause to words to a lattice, and back from a lattice to a distribution over
//! what may have been said. The vocabulary is the town file's; the phonetics is
//! `russian::transcribe_russian` in the speaker's way of speaking; the listener decodes
//! with the ways of speaking the listener knows.
use super::{Frame, Sex, Sym, Town, When};
use crate::phoneme::{
    log_sum_exp, ArcProsody, LatticeArc, LatticeNode, NodeId, Phone, PhonemeLattice,
};
use crate::russian::{transcribe_russian, DialectProfile, VerbalAspect};
use std::collections::BTreeMap;

/// How the speaker came by it, as the words mark it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Grade {
    /// Unmarked: the speaker vouches from their own senses or reasoning.
    Direct,
    /// «Марфа говорит ...»
    Named(Sym),
    /// «говорят ...»
    Anonymous,
}

impl Grade {
    pub fn rank(self) -> u8 {
        match self {
            Grade::Direct => 0,
            Grade::Named(_) => 1,
            Grade::Anonymous => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Act {
    /// `doubt` is «якобы»: the speaker passes it on without standing behind it.
    Assert { frame: Frame, grade: Grade, doubt: bool },
    /// «кто взял рыбу ...»: the frame has no subject.
    AskWho(Frame),
    /// «где был Егор вчера вечером»
    AskWhere { who: Sym, when: Option<When> },
    Dunno,
    Again,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Case {
    Nom,
    Acc,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Tok {
    Name(Sym, Case),
    I,
    Noun(Sym),
    Obl(Sym),
    Place(Sym),
    Day(u32),
    Part(u8),
    Verb { pred: Sym, aspect: VerbalAspect, neg: bool, plural: bool },
    Weather(Sym),
    Says,
    TheySay,
    Allegedly,
    Who,
    Where,
    Dunno,
    Again,
}

struct Unit {
    text: String,
    tok: Tok,
}

/// Every prosodic word the town can utter, with its meaning tag.
fn units(town: &Town) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::new();
    let mut add = |text: &str, tok: Tok| {
        if !out.iter().any(|u| u.text == text && u.tok == tok) {
            out.push(Unit {
                text: text.to_string(),
                tok,
            })
        }
    };
    let w = &town.words;
    add(&w.i, Tok::I);
    add(&w.says, Tok::Says);
    add(&w.they_say, Tok::TheySay);
    add(&w.allegedly, Tok::Allegedly);
    add(&w.who, Tok::Who);
    add(&w.where_, Tok::Where);
    add(&w.dunno, Tok::Dunno);
    add(&w.again, Tok::Again);
    add(&w.today, Tok::Day(0));
    add(&w.yesterday, Tok::Day(1));
    for (i, (word, _)) in town.parts.iter().enumerate() {
        add(word, Tok::Part(i as u8));
    }
    for (s, r) in &town.residents {
        add(&r.noun.nom, Tok::Name(*s, Case::Nom));
        if let Some(acc) = &r.noun.acc {
            add(acc, Tok::Name(*s, Case::Acc));
        }
    }
    for (s, p) in &town.places {
        add(&p.loc, Tok::Place(*s));
    }
    let past = |pred: Sym, aspect, forms: &super::PastForms, neg: Option<&super::PastForms>,
                    add: &mut dyn FnMut(&str, Tok)| {
        for (form, plural) in [(&forms.m, false), (&forms.f, false), (&forms.pl, true)] {
            add(form, Tok::Verb { pred, aspect, neg: false, plural });
        }
        let negated = |form: &str| format!("не {form}");
        let n = match neg {
            Some(n) => [n.m.clone(), n.f.clone(), n.pl.clone()],
            None => [negated(&forms.m), negated(&forms.f), negated(&forms.pl)],
        };
        for (form, plural) in n.iter().zip([false, false, true]) {
            add(form, Tok::Verb { pred, aspect, neg: true, plural });
        }
    };
    past(town.at, VerbalAspect::Imperfective, &w.be, Some(&w.be_neg), &mut add);
    past(town.lie, VerbalAspect::Imperfective, &w.lie, None, &mut add);
    for (s, a) in &town.actions {
        past(*s, VerbalAspect::Imperfective, &a.verb.ipf, None, &mut add);
        if let Some(pf) = &a.verb.pf {
            past(*s, VerbalAspect::Perfective, pf, None, &mut add);
        }
        for obj in a.object.iter().chain(&a.object_kinds) {
            let n = &town.nouns[obj];
            add(n.acc.as_deref().unwrap_or(&n.nom), Tok::Noun(*obj));
        }
        if let Some(o) = &a.oblique {
            for kind in &o.kinds {
                add(&oblique_words(town, o, *kind), Tok::Obl(*kind));
            }
        }
    }
    for (s, weather) in &town.weather {
        add(&weather.ipf, Tok::Weather(*s));
    }
    out
}

fn oblique_words(town: &Town, o: &super::Oblique, kind: Sym) -> String {
    let n = &town.nouns[&kind];
    let form = if o.genitive { &n.gen } else { &n.acc };
    format!("{} {}", o.prep, form.as_deref().unwrap_or(&n.nom))
}

fn when_words(town: &Town, when: When, now: When) -> Option<String> {
    let day = match now.day.checked_sub(when.day)? {
        0 => &town.words.today,
        1 => &town.words.yesterday,
        _ => return None,
    };
    Some(format!("{day} {}", town.parts[when.part as usize].0))
}

fn clause(town: &Town, f: &Frame, speaker: Sym, now: When, who: bool) -> Option<String> {
    let w = &town.words;
    let mut words: Vec<String> = Vec::new();
    if let Some(weather) = town.weather.get(&f.pred) {
        words.push(weather.ipf.clone());
    } else {
        let sex = match f.subj {
            Some(s) if !who => {
                words.push(if s == speaker {
                    w.i.clone()
                } else {
                    town.residents.get(&s)?.noun.nom.clone()
                });
                Some(town.residents.get(&s)?.sex)
            }
            _ if who => {
                words.push(w.who.clone());
                Some(Sex::M)
            }
            _ => None,
        };
        let forms = if f.pred == town.at {
            if f.positive { &w.be } else { &w.be_neg }
        } else if f.pred == town.lie {
            &w.lie
        } else {
            let a = town.actions.get(&f.pred)?;
            match f.aspect {
                VerbalAspect::Imperfective => &a.verb.ipf,
                VerbalAspect::Perfective => a.verb.pf.as_ref()?,
            }
        };
        let form = match sex {
            Some(Sex::M) => &forms.m,
            Some(Sex::F) => &forms.f,
            None => &forms.pl,
        };
        words.push(if f.positive || f.pred == town.at {
            form.clone()
        } else {
            format!("не {form}")
        });
        if let Some(obj) = f.obj {
            let n = town.nouns.get(&obj)?;
            words.push(n.acc.clone().unwrap_or(n.nom.clone()));
        }
        if let Some(kind) = f.obl {
            let a = town.actions.get(&f.pred)?;
            words.push(oblique_words(town, a.oblique.as_ref()?, kind));
        }
    }
    if let Some(p) = f.place {
        words.push(town.places.get(&p)?.loc.clone());
    }
    if let Some(t) = f.when {
        words.push(when_words(town, t, now)?);
    }
    Some(words.join(" "))
}

/// The words for a speech act, or `None` if the town's language cannot say it
/// (for instance a date more than a day back: old news loses its date).
pub fn wording(town: &Town, act: &Act, speaker: Sym, now: When) -> Option<String> {
    let w = &town.words;
    Some(match act {
        Act::Assert { frame, grade, doubt } => {
            let mut s = String::new();
            match grade {
                Grade::Direct => {}
                Grade::Named(x) => {
                    s += &format!("{} {} ", town.residents.get(x)?.noun.nom, w.says)
                }
                Grade::Anonymous => s += &format!("{} ", w.they_say),
            }
            if *doubt {
                s += &format!("{} ", w.allegedly);
            }
            s + &clause(town, frame, speaker, now, false)?
        }
        Act::AskWho(frame) => clause(town, frame, speaker, now, true)?,
        Act::AskWhere { who, when } => {
            let r = town.residents.get(who)?;
            let be = match r.sex {
                Sex::M => &w.be.m,
                Sex::F => &w.be.f,
            };
            let mut s = format!("{} {} {}", w.where_, be, r.noun.nom);
            if let Some(t) = when {
                s += &format!(" {}", when_words(town, *t, now)?);
            }
            s
        }
        Act::Dunno => w.dunno.clone(),
        Act::Again => w.again.clone(),
    })
}

/// What leaves the mouth: exactly the phones of the words in the speaker's own way
/// of speaking, one after another, with a break between prosodic words. All doubt
/// about what was said is put in by the channel, none by the speaker.
pub fn utter(town: &Town, words: &str, dialect: DialectProfile) -> PhonemeLattice {
    let mut nodes = vec![LatticeNode { frame_20ms: 0 }];
    let mut arcs = Vec::new();
    let mut frame = 0u16;
    let mut push = |phone: Phone, frames: u16, prosody: ArcProsody, nodes: &mut Vec<LatticeNode>| {
        frame += frames;
        nodes.push(LatticeNode { frame_20ms: frame });
        arcs.push(LatticeArc {
            src: NodeId(nodes.len() as u16 - 2),
            dst: NodeId(nodes.len() as u16 - 1),
            phone,
            log_prob: 0.0,
            prosody,
        });
    };
    let segments = transcribe_russian(words, dialect);
    let last = segments.len().saturating_sub(1);
    for (i, t) in segments.iter().enumerate() {
        let (frames, prosody) = if t.primary.is_vowel() {
            let frames = if t.stressed { 7 } else { 3 };
            (frames, ArcProsody::neutral_vowel(frames * 20))
        } else {
            (3, ArcProsody::neutral_consonant(60, t.primary.voiced_obstruent() == t.primary))
        };
        push(t.primary, frames, prosody, &mut nodes);
        if i < last && (t.prosodic_word_end || t.phrase_pause_after) {
            push(Phone::WordBreak, 0, ArcProsody::zero_word_break(), &mut nodes);
        }
    }
    PhonemeLattice {
        nodes,
        arcs,
        total_frames: frame,
        snr_db: town.voice_db,
        retained_mass: 1.0,
        aligned_paths: false,
    }
}

/// A dictionary: every unit pronounced in each of some ways of speaking.
pub struct Lexicon {
    entries: Vec<(Vec<Phone>, Tok)>,
}

/// One listener's ears. A neighbour whose way of speaking the listener knows is
/// decoded as that way of speaking; a stranger's accent, or an unknown voice, is
/// decoded against everything the listener knows.
pub struct Ears {
    all: Lexicon,
    by_speaker: BTreeMap<Sym, Lexicon>,
}

impl Ears {
    pub fn new(town: &Town, listener: Sym) -> Self {
        let knows = &town.residents[&listener].knows;
        Ears {
            all: Lexicon::new(town, knows),
            by_speaker: town
                .residents
                .iter()
                .filter(|(_, r)| knows.contains(&r.dialect))
                .map(|(s, r)| (*s, Lexicon::new(town, &[r.dialect])))
                .collect(),
        }
    }

    pub fn lexicon(&self, voice: Option<Sym>) -> &Lexicon {
        voice.and_then(|v| self.by_speaker.get(&v)).unwrap_or(&self.all)
    }
}

/// The phones of each prosodic word of a text, as the synthesizer will say it.
fn prosodic_words(text: &str, dialect: DialectProfile) -> Vec<Vec<Phone>> {
    let mut words = vec![Vec::new()];
    for t in transcribe_russian(text, dialect) {
        words.last_mut().unwrap().push(t.primary);
        if t.prosodic_word_end || t.phrase_pause_after {
            words.push(Vec::new());
        }
    }
    words.retain(|w| !w.is_empty());
    words
}

/// Every unit of the town's language must be one prosodic word in every way of
/// speaking, so that the listener's stretches line up with the speaker's words.
pub fn check_language(town: &Town) -> Result<(), super::TownError> {
    for unit in units(town) {
        for d in DialectProfile::STANDARD_VARIANTS {
            if prosodic_words(&unit.text, *d).len() != 1 {
                return Err(super::TownError(format!(
                    "«{}» is not a single prosodic word",
                    unit.text
                )));
            }
        }
    }
    Ok(())
}

impl Lexicon {
    pub fn new(town: &Town, knows: &[DialectProfile]) -> Self {
        let mut entries: Vec<(Vec<Phone>, Tok)> = Vec::new();
        for unit in units(town) {
            for d in knows {
                // A unit of several prosodic words is said as one stretch of the lattice
                // only if it has no inner break; such units are split at authoring time.
                let words = prosodic_words(&unit.text, *d);
                let phones: Vec<Phone> = words.concat();
                if !phones.is_empty() && !entries.contains(&(phones.clone(), unit.tok)) {
                    entries.push((phones, unit.tok));
                }
            }
        }
        Self { entries }
    }
}

/// One thing the lattice may have said, with the listener's posterior for it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reading {
    pub act: Act,
    pub mass: f32,
}

/// The listener's whole posterior. `unresolved` is the mass of everything that
/// matched no sentence of the town's language.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Hearing {
    pub readings: Vec<Reading>,
    pub unresolved: f32,
}

impl Hearing {
    /// Posterior mass of having been told something that guarantees `frame`
    /// at this grade or a stronger one, without the speaker's own doubt.
    pub fn entailed(&self, frame: &Frame, grade_rank: u8, allow_doubt: bool) -> f32 {
        self.readings
            .iter()
            .filter(|r| match &r.act {
                Act::Assert { frame: f, grade, doubt } => {
                    f.entails(frame) && grade.rank() <= grade_rank && (allow_doubt || !*doubt)
                }
                _ => false,
            })
            .map(|r| r.mass)
            .sum()
    }

    pub fn best(&self) -> Option<&Reading> {
        self.readings
            .iter()
            .max_by(|a, b| a.mass.total_cmp(&b.mass))
    }
}

fn interpret(town: &Town, toks: &[Tok], speaker: Option<Sym>, now: When) -> Option<Act> {
    let mut source = None;
    let mut anonymous = false;
    let mut doubt = false;
    let mut subj = None;
    let mut me = false;
    let mut who = false;
    let mut where_ = false;
    let mut verb = None;
    let mut weather = None;
    let mut obj = None;
    let mut obl = None;
    let mut place = None;
    let mut day = None;
    let mut part = None;
    let mut names: Vec<Sym> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match *t {
            Tok::Dunno | Tok::Again if toks.len() == 1 => {
                return Some(if *t == Tok::Dunno { Act::Dunno } else { Act::Again })
            }
            Tok::Dunno | Tok::Again => return None,
            Tok::Says => {
                // The name right before «говорит» is the source, not the subject.
                if i == 0 || source.is_some() {
                    return None;
                }
                match toks[i - 1] {
                    Tok::Name(s, Case::Nom) => {
                        source = Some(s);
                        names.pop();
                    }
                    _ => return None,
                }
            }
            Tok::TheySay if !anonymous => anonymous = true,
            Tok::Allegedly if !doubt => doubt = true,
            Tok::Name(s, Case::Nom) => names.push(s),
            Tok::Name(..) => return None,
            Tok::I if !me => me = true,
            Tok::Who if !who => who = true,
            Tok::Where if !where_ => where_ = true,
            Tok::Verb { pred, aspect, neg, plural } if verb.is_none() => {
                verb = Some((pred, aspect, neg, plural))
            }
            Tok::Weather(s) if weather.is_none() => weather = Some(s),
            Tok::Noun(s) if obj.is_none() => obj = Some(s),
            Tok::Obl(s) if obl.is_none() => obl = Some(s),
            Tok::Place(s) if place.is_none() => place = Some(s),
            Tok::Day(d) if day.is_none() => day = Some(d),
            Tok::Part(p) if part.is_none() => part = Some(p),
            _ => return None,
        }
    }
    if names.len() > 1 || (me && !names.is_empty()) {
        return None;
    }
    if me {
        subj = Some(speaker?);
    } else if let Some(n) = names.first() {
        subj = Some(*n);
    }
    // A day part alone is not a date the town's language uses.
    let when = match (day, part) {
        (Some(d), Some(p)) => Some(When {
            day: now.day.checked_sub(d)?,
            part: p,
        }),
        (None, None) => None,
        _ => return None,
    };
    if where_ {
        let (pred, _, neg, _) = verb?;
        if pred != town.at || neg || who || place.is_some() || source.is_some() || anonymous || doubt {
            return None;
        }
        return Some(Act::AskWhere { who: subj?, when });
    }
    let frame = if let Some(pred) = weather {
        if verb.is_some() || subj.is_some() || who {
            return None;
        }
        Frame {
            subj: None,
            pred,
            aspect: VerbalAspect::Imperfective,
            obj,
            obl,
            place,
            when,
            positive: true,
        }
    } else {
        let (pred, aspect, neg, plural) = verb?;
        // An impersonal plural has no subject; a singular verb needs one, or «кто».
        if plural == (subj.is_some() || who) {
            return None;
        }
        Frame {
            subj,
            pred,
            aspect,
            obj,
            obl,
            place,
            when,
            positive: !neg,
        }
    };
    if who {
        if source.is_some() || anonymous || doubt || !frame.positive {
            return None;
        }
        return Some(Act::AskWho(frame));
    }
    let grade = match (source, anonymous) {
        (Some(s), false) => Grade::Named(s),
        (None, true) => Grade::Anonymous,
        (None, false) => Grade::Direct,
        _ => return None,
    };
    Some(Act::Assert { frame, grade, doubt })
}

fn afforded(town: &Town, act: &Act) -> bool {
    match act {
        Act::Assert { frame, grade, .. } => {
            town.afforded(frame) && !matches!(grade, Grade::Named(s) if !town.residents.contains_key(s))
        }
        Act::AskWho(f) => town.afforded(f),
        Act::AskWhere { .. } | Act::Dunno | Act::Again => true,
    }
}

/// Decode a received lattice. `speaker` is who the listener takes the voice to be,
/// which is what «я» refers to.
///
/// The listener assumes the speaker is talking the town's language. Each stretch
/// between word breaks is a word; its likelihood under a dictionary entry is the
/// product of the channel's per-phone posteriors, against the alternative of a word
/// the listener does not know (any phone equally likely). A sentence is a product of
/// stretches. The posterior over meanings is Bayes over that: what the town's laws
/// afford has prior weight 1, a sentence the grammar or the laws do not allow has
/// weight `implausible`, and unknown words are simply not understood.
pub fn hear(
    town: &Town,
    lexicon: &Lexicon,
    lattice: &PhonemeLattice,
    speaker: Option<Sym>,
    now: When,
) -> Hearing {
    let n = lattice.nodes.len();
    let mut by_src: Vec<Vec<&LatticeArc>> = vec![Vec::new(); n];
    for a in &lattice.arcs {
        by_src[a.src.0 as usize].push(a);
    }
    // Cut the lattice at its boundary arcs.
    let mut stretches: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut u = 0usize;
    let deaf = Hearing {
        readings: Vec::new(),
        unresolved: 1.0,
    };
    while u + 1 < n {
        let arcs = &by_src[u];
        if arcs.is_empty() {
            return deaf;
        }
        let boundary = arcs.iter().filter(|a| a.phone.is_boundary()).count();
        if boundary == arcs.len() {
            if u > start {
                stretches.push((start, u));
            }
            u = arcs[0].dst.0 as usize;
            start = u;
        } else if boundary == 0 {
            let dst = arcs[0].dst.0 as usize;
            if arcs.iter().any(|a| a.dst.0 as usize != dst) {
                return deaf;
            }
            u = dst;
        } else {
            return deaf;
        }
    }
    if u > start {
        stretches.push((start, u));
    }
    if stretches.is_empty() {
        return deaf;
    }
    // Posterior of each dictionary entry on each stretch.
    let phones = Phone::CONSONANTS_AND_VOWELS.len() as f32;
    let mut options: Vec<Vec<(Tok, f32)>> = Vec::new();
    let mut known = 1.0f32;
    for &(a, b) in &stretches {
        let len = b - a;
        // Homophones share the likelihood of their common pronunciation equally.
        let mut by_phones: BTreeMap<&[Phone], Vec<Tok>> = BTreeMap::new();
        for (phones, tok) in &lexicon.entries {
            if phones.len() == len {
                let toks = by_phones.entry(phones.as_slice()).or_default();
                if !toks.contains(tok) {
                    toks.push(*tok);
                }
            }
        }
        let mut found: BTreeMap<Tok, f32> = BTreeMap::new();
        // An unknown word: every phone of the inventory equally likely at each place,
        // measured against the same per-place normalisation as the arcs.
        let stranger: f32 = (a..b)
            .map(|u| {
                let z = by_src[u]
                    .iter()
                    .fold(f32::NEG_INFINITY, |acc, arc| log_sum_exp(acc, arc.log_prob));
                z - phones.ln()
            })
            .sum::<f32>()
            .exp();
        let mut total = stranger;
        for (phones, toks) in by_phones {
            let mut score = 0f32;
            for (k, want) in phones.iter().enumerate() {
                match by_src[a + k].iter().find(|arc| arc.phone == *want) {
                    Some(arc) => score += arc.log_prob,
                    None => {
                        score = f32::NEG_INFINITY;
                        break;
                    }
                }
            }
            if score > f32::NEG_INFINITY {
                total += score.exp();
                let share = score.exp() / toks.len() as f32;
                for tok in toks {
                    *found.entry(tok).or_insert(0.0) += share;
                }
            }
        }
        let mut list: Vec<(Tok, f32)> = found
            .into_iter()
            .map(|(tok, l)| (tok, l / total))
            .filter(|(_, m)| *m > 1e-5)
            .collect();
        known *= list.iter().map(|x| x.1).sum::<f32>();
        list.sort_by(|x, y| y.1.total_cmp(&x.1));
        list.truncate(6);
        options.push(list);
    }
    // Sentences are products of stretches.
    let mut beam: Vec<(Vec<Tok>, f32)> = vec![(Vec::new(), 1.0)];
    for list in &options {
        let mut next = Vec::new();
        for (toks, m) in &beam {
            for (tok, p) in list {
                let mut t = toks.clone();
                t.push(*tok);
                next.push((t, m * p));
            }
        }
        next.sort_by(|x, y| y.1.total_cmp(&x.1));
        next.truncate(400);
        beam = next;
    }
    let mut masses: BTreeMap<Act, f32> = BTreeMap::new();
    for (toks, m) in &beam {
        if let Some(act) = interpret(town, toks, speaker, now) {
            *masses.entry(act).or_insert(0.0) += m;
        }
    }
    let parsed: f32 = masses.values().sum();
    let mut weighted: Vec<(Act, f32)> = masses
        .into_iter()
        .map(|(act, m)| {
            let prior = if afforded(town, &act) { 1.0 } else { town.implausible };
            (act, m * prior)
        })
        .collect();
    // Known words that make no sentence, and words not known at all.
    let salad = town.implausible * (known - parsed).max(0.0);
    let z: f32 = weighted.iter().map(|x| x.1).sum::<f32>() + salad + (1.0 - known).max(0.0);
    if !(z > 0.0) {
        return deaf;
    }
    weighted.sort_by(|x, y| y.1.total_cmp(&x.1));
    let readings: Vec<Reading> = weighted
        .into_iter()
        .map(|(act, m)| Reading { act, mass: m / z })
        .collect();
    let unresolved = (1.0 - readings.iter().map(|r| r.mass).sum::<f32>()).max(0.0);
    Hearing { readings, unresolved }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a clean channel a listener who knows the speaker's way of speaking
    /// recovers exactly what was meant, for every clause shape the town can say.
    #[test]
    fn every_sayable_act_survives_a_clean_channel() {
        let town = Town::parse(include_str!("../../towns/ustye.toml")).unwrap();
        let now = When { day: 3, part: 2 };
        let people: Vec<Sym> = town.residents.keys().copied().collect();
        let mut said = 0;
        for d in DialectProfile::STANDARD_VARIANTS {
            let lexicon = Lexicon::new(&town, &[*d]);
            let mut check = |act: Act, speaker: Sym| {
                let Some(words) = wording(&town, &act, speaker, now) else {
                    return;
                };
                let h = hear(&town, &lexicon, &utter(&town, &words, *d), Some(speaker), now);
                let total: f32 = h.readings.iter().map(|r| r.mass).sum();
                assert!(total > 0.99, "«{words}» {total}");
                assert!(h.readings.iter().any(|r| r.act == act && r.mass > 0.01), "«{words}»");
                // The only rivals on a clean channel are true homophones in this way of
                // speaking (Moscow «пали́л» and «поли́л», for one).
                for r in h.readings.iter().filter(|r| r.mass > 0.01) {
                    let other = wording(&town, &r.act, speaker, now).unwrap();
                    assert_eq!(prosodic_words(&other, *d), prosodic_words(&words, *d), "«{words}» / «{other}»");
                }
                said += 1;
            };
            for (pred, a) in &town.actions {
                for (t, thing) in &town.things {
                    if !a.kinds().contains(&thing.kind) {
                        continue;
                    }
                    let _ = t;
                    let (obj, obl) = a.slots(Some(thing.kind));
                    for subj in people.iter().map(|p| Some(*p)).chain([None]) {
                        for aspect in [VerbalAspect::Imperfective, VerbalAspect::Perfective] {
                            for positive in [true, false] {
                                for when in [None, Some(When { day: 2, part: 3 })] {
                                    let frame = Frame {
                                        subj,
                                        pred: *pred,
                                        aspect,
                                        obj,
                                        obl,
                                        place: Some(thing.at),
                                        when,
                                        positive,
                                    };
                                    for (grade, doubt) in [
                                        (Grade::Direct, false),
                                        (Grade::Named(people[1]), false),
                                        (Grade::Anonymous, true),
                                    ] {
                                        check(Act::Assert { frame, grade, doubt }, people[0]);
                                    }
                                    if subj.is_none() && positive {
                                        check(Act::AskWho(frame), people[0]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for who in &people {
                check(Act::AskWhere { who: *who, when: Some(When { day: 3, part: 0 }) }, people[0]);
            }
            check(Act::Dunno, people[0]);
            check(Act::Again, people[0]);
        }
        assert!(said > 1000, "{said}");
    }
}
