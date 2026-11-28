//! Oral transmission and comparative reconstruction over stressed phone strings.
//! The two valleys model selected isoglosses. See `docs/PHILOLOGY_DRIFT.md`.
use crate::phoneme::Phone;
use rustfst::algorithms::compose::compose;
use rustfst::prelude::*;

/// Negative natural logarithms of path probabilities. Zero is the epsilon label.
pub type Lattice = VectorFst<LogWeight>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Valley {
    North,
    South(Vocalism),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vocalism {
    Strong,
    Zhizdra,
    Don,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Plain,
    Yat,
    ThirdPerson,
}

/// A lexical mark is consumed by the first speaker. Only stress has an acoustic correlate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub phone: Phone,
    pub stressed: bool,
    origin: Origin,
}

impl Segment {
    pub fn plain(phone: Phone) -> Self {
        Self { phone, stressed: false, origin: Origin::Plain }
    }

    fn label(self) -> Label {
        self.phone as Label + 64 * self.stressed as Label + 128 * self.origin as Label
    }

    fn from_label(label: Label) -> Self {
        let phone = Phone::ALL[(label % 64 - 1) as usize];
        Self {
            phone, stressed: label & 64 != 0,
            origin: match label / 128 { 1 => Origin::Yat, 2 => Origin::ThirdPerson, _ => Origin::Plain },
        }
    }

    fn surface(self, phone: Phone) -> Self {
        Self { phone, stressed: self.stressed && phone.is_vowel(), origin: Origin::Plain }
    }
}

/// Compact broad IPA. Spaces join prosodic words and newlines separate verses.
/// ˈ immediately precedes a stressed nucleus, ѣ marks lexical yat, and t³ marks verbal -т.
pub fn read_score(ipa: &str) -> Result<Vec<Segment>, String> {
    let mut rest = ipa;
    let mut verse = Vec::new();
    while !rest.is_empty() {
        let stressed = rest.starts_with('ˈ');
        if stressed { rest = &rest['ˈ'.len_utf8()..]; }
        let (token, phone, origin) = if rest.starts_with('ѣ') {
            ("ѣ", Phone::E, Origin::Yat)
        } else if rest.starts_with("t³") {
            ("t³", Phone::T, Origin::ThirdPerson)
        } else if rest.starts_with('\n') {
            ("\n", Phone::PhraseBreak, Origin::Plain)
        } else if rest.starts_with(' ') {
            (" ", Phone::WordBreak, Origin::Plain)
        } else {
            let p = Phone::CONSONANTS_AND_VOWELS.iter().copied()
                .filter(|p| rest.starts_with(p.ipa())).max_by_key(|p| p.ipa().len())
                .ok_or_else(|| format!("unknown phone at {rest:?}"))?;
            (p.ipa(), p, Origin::Plain)
        };
        if stressed && !phone.is_vowel() { return Err(format!("stress before {token}")); }
        verse.push(Segment { phone, stressed, origin });
        rest = &rest[token.len()..];
    }
    Ok(verse)
}

fn alphabet() -> Vec<Segment> {
    let mut symbols = Vec::new();
    for &p in Phone::ALL {
        let s = Segment::plain(p);
        symbols.push(s);
        if p.is_vowel() { symbols.push(Segment { stressed: true, ..s }); }
    }
    symbols.extend(read_score("ѣˈѣt³").unwrap());
    symbols
}

fn edge(f: &mut Lattice, from: StateId, to: StateId, i: Label, o: Label, prob: f32) {
    f.add_tr(from, Tr::new(i, o, -prob.ln(), to)).unwrap();
}

pub fn accept(verse: &[Segment]) -> Lattice {
    let mut f = Lattice::new();
    let mut at = f.add_state();
    f.set_start(at).unwrap();
    for s in verse {
        let to = f.add_state();
        edge(&mut f, at, to, s.label(), s.label(), 1.0);
        at = to;
    }
    f.set_final(at, 0.0).unwrap();
    f
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Initial { Edge, Consonant, U, OtherVowel }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Nucleus { WeakOrAbsent, Low, Mid, High }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Right { initial: Initial, nucleus: Nucleus }

impl Right {
    const END: Self = Self { initial: Initial::Edge, nucleus: Nucleus::WeakOrAbsent };

    fn prepend(self, s: Segment) -> Self {
        use Phone::*;
        if s.phone.is_boundary() || s.phone == Noise { return Self::END; }
        if !s.phone.is_vowel() { return Self { initial: Initial::Consonant, ..self }; }
        let nucleus = if !s.stressed { Nucleus::WeakOrAbsent } else { match s.phone {
            A => Nucleus::Low, I | Y | U | NearI => Nucleus::High, _ => Nucleus::Mid,
        }};
        Self { initial: if s.phone == U { Initial::U } else { Initial::OtherVowel }, nucleus }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Previous { Edge, Hard, Soft, Vowel }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Left { previous: Previous, past_stress: bool }

impl Left {
    const START: Self = Self { previous: Previous::Edge, past_stress: false };

    fn append(self, s: Segment) -> Self {
        let p = s.phone;
        if p.is_boundary() || p == Phone::Noise { return Self::START; }
        let previous = if p.is_vowel() { Previous::Vowel } else if p.is_palatalized() {
            Previous::Soft
        } else { Previous::Hard };
        Self { previous, past_stress: self.past_stress || s.stressed }
    }
}

type Choices = [(Option<Phone>, f32); 2];

fn fixed(p: Phone) -> Choices { [(Some(p), 1.0), (None, 0.0)] }
fn variants(p: Phone, other: Option<Phone>, fraction: f32) -> Choices {
    [(Some(p), 1.0 - fraction), (other, fraction)]
}

impl Valley {
    fn realize(self, s: Segment, l: Left, r: Right) -> Choices {
        use Phone::*;
        let p = s.phone;
        match self {
            Self::North => match p {
                E if s.origin == Origin::Yat && s.stressed => variants(E, Some(I), 0.45),
                O if !s.stressed => variants(O, Some(OpenO), 0.55),
                Ch => fixed(Ts),
                V if l.previous == Previous::Vowel => match r.initial {
                    Initial::U => variants(W, None, 0.35),
                    Initial::OtherVowel => fixed(W),
                    _ => fixed(V),
                },
                _ => fixed(p),
            },
            Self::South(system) => {
                if p == G || p == Gamma {
                    return fixed(if r.initial == Initial::Edge { X } else { Gamma });
                }
                if s.origin == Origin::ThirdPerson && r.initial == Initial::Edge {
                    return variants(T, Some(Tj), 0.85);
                }
                if s.stressed || !matches!(p, A | E | Eps | O | OpenO) { return fixed(p); }
                if l.past_stress { return fixed(Schwa); }
                let soft = l.previous == Previous::Soft;
                if !soft && matches!(p, E | Eps) { return fixed(p); }
                let dissimilates = match system {
                    Vocalism::Strong => false,
                    Vocalism::Zhizdra => r.nucleus == Nucleus::Low,
                    Vocalism::Don => matches!(r.nucleus, Nucleus::Low | Nucleus::Mid),
                };
                let vowel = match (r.nucleus, soft, dissimilates) {
                    (Nucleus::WeakOrAbsent, true, _) => NearI,
                    (Nucleus::WeakOrAbsent, false, _) => Schwa,
                    (_, true, true) => I,
                    (_, false, true) => Schwa,
                    _ => A,
                };
                fixed(vowel)
            }
        }
    }
}

/// Compile a bimachine. Guess the suffix class, then check it on every arc and at
/// end of input. For each input there is exactly one consistent context sequence.
fn contextual(rule: impl Fn(Segment, Left, Right) -> Choices) -> Lattice {
    use std::collections::{BTreeMap, BTreeSet};
    let symbols = alphabet();
    let mut rights = BTreeSet::from([Right::END]);
    for _ in 0..2 { // the next segment and the next nucleus suffice
        for r in rights.clone() { rights.extend(symbols.iter().map(|&s| r.prepend(s))); }
    }
    let mut lefts = BTreeSet::from([Left::START]);
    for _ in 0..2 {
        for l in lefts.clone() { lefts.extend(symbols.iter().map(|&s| l.append(s))); }
    }
    let mut f = Lattice::new();
    let start = f.add_state();
    f.set_start(start).unwrap();
    let mut states = BTreeMap::new();
    for &l in &lefts {
        for &r in &rights {
            let id = f.add_state();
            states.insert((l, r), id);
            if l == Left::START { edge(&mut f, start, id, EPS_LABEL, EPS_LABEL, 1.0); }
            if r == Right::END { f.set_final(id, 0.0).unwrap(); }
        }
    }
    for &l in &lefts {
        for &s in &symbols {
            for &r in &rights {
                let from = states[&(l, r.prepend(s))];
                let to = states[&(l.append(s), r)];
                for (phone, mass) in rule(s, l, r) {
                    if mass > 0.0 {
                        let out = phone.map_or(EPS_LABEL, |p| s.surface(p).label());
                        edge(&mut f, from, to, s.label(), out, mass);
                    }
                }
            }
        }
    }
    tr_sort(&mut f, ILabelCompare {});
    f
}

fn compose_log(input: &Lattice, rule: &Lattice) -> Lattice {
    compose::<_, Lattice, Lattice, _, _, _>(input, rule).expect("valid log-semiring composition")
}

fn apply(input: &Lattice, rule: &Lattice) -> Lattice {
    let mut f: Lattice = compose_log(input, rule);
    project(&mut f, ProjectType::ProjectOutput);
    f
}

fn phone_map(arcs: impl IntoIterator<Item = (Segment, Segment)>) -> Lattice {
    let mut f = Lattice::new();
    let state = f.add_state();
    f.set_start(state).unwrap();
    f.set_final(state, 0.0).unwrap();
    for (i, o) in arcs { edge(&mut f, state, state, i.label(), o.label(), 1.0); }
    tr_sort(&mut f, ILabelCompare {});
    f
}

/// Compiled independently of any verse, recording, or candidate proto-form.
pub struct Tradition {
    speaker: Vec<Lattice>,
    inverse: Vec<Lattice>,
    ear: Lattice,
}

impl Tradition {
    pub fn new(valley: Valley) -> Self {
        use Phone::*;
        let mut speaker = vec![contextual(|s, l, r| valley.realize(s, l, r))];
        if let Valley::South(_) = valley {
            speaker.push(contextual(|s, l, r| {
                if s.phone == Schwa && !s.stressed && l.past_stress
                    && matches!(l.previous, Previous::Hard | Previous::Soft)
                    && r.initial == Initial::Consonant {
                    variants(Schwa, None, 0.28)
                } else { fixed(s.phone) }
            }));
        }
        let inverse = speaker.iter().rev().map(|stage| {
            let mut f = stage.clone();
            invert(&mut f);
            tr_sort(&mut f, ILabelCompare {});
            f
        }).collect();
        let ear = phone_map(alphabet().into_iter().filter(|s| s.origin == Origin::Plain).map(|s| {
            let heard = match (valley, s.phone) {
                (Valley::North, OpenO) => O,
                (Valley::North, Ch) => Ts,
                (Valley::South(_), TurnA) => A,
                _ => s.phone,
            };
            (s, s.surface(heard))
        }));
        Self { speaker, inverse, ear }
    }

    pub fn pronunciation(&self, memory: &[Segment]) -> Lattice {
        self.speaker.iter().fold(accept(memory), |f, rule| apply(&f, rule))
    }

    pub fn hear(&self, acoustic: &Lattice) -> Lattice { apply(acoustic, &self.ear) }
}

/// Log of the summed mass of all paths spelling one reading.
pub fn log_mass(f: &Lattice, reading: &[Segment]) -> f32 {
    let matched: Lattice = compose_log(f, &accept(reading));
    match matched.start() {
        None => f32::NEG_INFINITY,
        Some(start) => -shortest_distance(&matched, true).unwrap()[start as usize].value(),
    }
}
