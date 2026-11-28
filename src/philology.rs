//! Oral transmission and comparative reconstruction over stressed phone strings.
//! The two valleys model selected isoglosses. See `docs/PHILOLOGY_DRIFT.md`.
use crate::phoneme::{
    ArcProsody, BandAttenuation, LatticeArc, LatticeNode, NodeId, Phone, PhonemeLattice,
};
use rustfst::algorithms::compose::compose;
use rustfst::algorithms::determinize::determinize;
use rustfst::algorithms::rm_epsilon::rm_epsilon;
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
        Self {
            phone,
            stressed: false,
            origin: Origin::Plain,
        }
    }

    fn label(self) -> Label {
        self.phone as Label + 64 * self.stressed as Label + 128 * self.origin as Label
    }

    fn from_label(label: Label) -> Self {
        let phone = Phone::ALL[(label % 64 - 1) as usize];
        Self {
            phone,
            stressed: label & 64 != 0,
            origin: match label / 128 {
                1 => Origin::Yat,
                2 => Origin::ThirdPerson,
                _ => Origin::Plain,
            },
        }
    }

    fn surface(self, phone: Phone) -> Self {
        Self {
            phone,
            stressed: self.stressed && phone.is_vowel(),
            origin: Origin::Plain,
        }
    }
}

/// Compact broad IPA. Spaces join prosodic words and newlines separate verses.
/// ˈ immediately precedes a stressed nucleus, ѣ marks lexical yat, and t³ marks verbal -т.
pub fn read_score(ipa: &str) -> Result<Vec<Segment>, String> {
    let mut rest = ipa;
    let mut verse = Vec::new();
    while !rest.is_empty() {
        // A tie separator disambiguates touching stops/fricatives from affricates.
        if let Some(after) = rest.strip_prefix('·') {
            rest = after;
            continue;
        }
        let stressed = rest.starts_with('ˈ');
        if stressed {
            rest = &rest['ˈ'.len_utf8()..];
        }
        let (token, phone, origin) = if rest.starts_with('ѣ') {
            ("ѣ", Phone::E, Origin::Yat)
        } else if rest.starts_with("t³") {
            ("t³", Phone::T, Origin::ThirdPerson)
        } else if rest.starts_with('\n') {
            ("\n", Phone::PhraseBreak, Origin::Plain)
        } else if rest.starts_with(' ') {
            (" ", Phone::WordBreak, Origin::Plain)
        } else {
            let p = Phone::CONSONANTS_AND_VOWELS
                .iter()
                .copied()
                .filter(|p| rest.starts_with(p.ipa()))
                .max_by_key(|p| p.ipa().len())
                .ok_or_else(|| format!("unknown phone at {rest:?}"))?;
            (p.ipa(), p, Origin::Plain)
        };
        if stressed && !phone.is_vowel() {
            return Err(format!("stress before {token}"));
        }
        verse.push(Segment {
            phone,
            stressed,
            origin,
        });
        rest = &rest[token.len()..];
    }
    for pair in verse.windows(2) {
        if pair[0].origin == Origin::ThirdPerson && !pair[1].phone.is_boundary() {
            return Err("verbal -т must end its prosodic word".into());
        }
    }
    Ok(verse)
}

fn alphabet() -> Vec<Segment> {
    let mut symbols = Vec::new();
    for &p in Phone::ALL {
        let s = Segment::plain(p);
        symbols.push(s);
        if p.is_vowel() {
            symbols.push(Segment {
                stressed: true,
                ..s
            });
        }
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
enum Initial {
    Edge,
    Consonant,
    U,
    OtherVowel,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Nucleus {
    WeakOrAbsent,
    Low,
    Mid,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Right {
    initial: Initial,
    nucleus: Nucleus,
}

impl Right {
    const END: Self = Self {
        initial: Initial::Edge,
        nucleus: Nucleus::WeakOrAbsent,
    };

    fn prepend(self, s: Segment) -> Self {
        use Phone::*;
        if s.phone.is_boundary() || s.phone == Noise {
            return Self::END;
        }
        if !s.phone.is_vowel() {
            return Self {
                initial: Initial::Consonant,
                ..self
            };
        }
        let nucleus = if !s.stressed {
            Nucleus::WeakOrAbsent
        } else {
            match s.phone {
                A => Nucleus::Low,
                I | Y | U | NearI => Nucleus::High,
                _ => Nucleus::Mid,
            }
        };
        Self {
            initial: if s.phone == U {
                Initial::U
            } else {
                Initial::OtherVowel
            },
            nucleus,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Previous {
    Edge,
    Hard,
    Soft,
    Vowel,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Left {
    previous: Previous,
    past_stress: bool,
}

impl Left {
    const START: Self = Self {
        previous: Previous::Edge,
        past_stress: false,
    };

    fn append(self, s: Segment) -> Self {
        let p = s.phone;
        if p.is_boundary() || p == Phone::Noise {
            return Self::START;
        }
        let previous = if p.is_vowel() {
            Previous::Vowel
        } else if p.is_palatalized() {
            Previous::Soft
        } else {
            Previous::Hard
        };
        Self {
            previous,
            past_stress: self.past_stress || s.stressed,
        }
    }
}

type Choices = [(Option<Phone>, f32); 2];

fn fixed(p: Phone) -> Choices {
    [(Some(p), 1.0), (None, 0.0)]
}
fn variants(p: Phone, other: Option<Phone>, fraction: f32) -> Choices {
    [(Some(p), 1.0 - fraction), (other, fraction)]
}

impl Valley {
    fn realize(self, s: Segment, l: Left, r: Right) -> Choices {
        use Phone::*;
        let p = s.phone;
        if s.origin == Origin::ThirdPerson && r.initial != Initial::Edge {
            return [(None, 0.0); 2];
        }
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
                if s.origin == Origin::ThirdPerson {
                    return variants(T, Some(Tj), 0.85);
                }
                if s.stressed || !matches!(p, A | E | Eps | O | OpenO) {
                    return fixed(p);
                }
                if l.past_stress {
                    return fixed(Schwa);
                }
                let soft = l.previous == Previous::Soft;
                if !soft && matches!(p, E | Eps) {
                    return fixed(p);
                }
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
    for _ in 0..2 {
        // the next segment and the next nucleus suffice
        for r in rights.clone() {
            rights.extend(symbols.iter().map(|&s| r.prepend(s)));
        }
    }
    let mut lefts = BTreeSet::from([Left::START]);
    for _ in 0..2 {
        for l in lefts.clone() {
            lefts.extend(symbols.iter().map(|&s| l.append(s)));
        }
    }
    let mut f = Lattice::new();
    let start = f.add_state();
    f.set_start(start).unwrap();
    let mut states = BTreeMap::new();
    for &l in &lefts {
        for &r in &rights {
            let id = f.add_state();
            states.insert((l, r), id);
            if l == Left::START {
                edge(&mut f, start, id, EPS_LABEL, EPS_LABEL, 1.0);
            }
            if r == Right::END {
                f.set_final(id, 0.0).unwrap();
            }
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
    for (i, o) in arcs {
        edge(&mut f, state, state, i.label(), o.label(), 1.0);
    }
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
                if s.phone == Schwa
                    && !s.stressed
                    && l.past_stress
                    && matches!(l.previous, Previous::Hard | Previous::Soft)
                    && r.initial == Initial::Consonant
                {
                    variants(Schwa, None, 0.28)
                } else {
                    fixed(s.phone)
                }
            }));
        }
        let inverse = speaker
            .iter()
            .rev()
            .map(|stage| {
                let mut f = stage.clone();
                invert(&mut f);
                tr_sort(&mut f, ILabelCompare {});
                f
            })
            .collect();
        let ear = phone_map(
            alphabet()
                .into_iter()
                .filter(|s| s.origin == Origin::Plain)
                .map(|s| {
                    let heard = match (valley, s.phone) {
                        (Valley::North, OpenO) => O,
                        (Valley::North, Ch) => Ts,
                        (Valley::South(_), TurnA) => A,
                        _ => s.phone,
                    };
                    (s, s.surface(heard))
                }),
        );
        Self {
            speaker,
            inverse,
            ear,
        }
    }

    pub fn pronunciation(&self, memory: &[Segment]) -> Lattice {
        self.speaker
            .iter()
            .fold(accept(memory), |f, rule| apply(&f, rule))
    }

    pub fn hear(&self, acoustic: &Lattice) -> Lattice {
        apply(acoustic, &self.ear)
    }
}

/// Log of the summed mass of all paths spelling one reading.
pub fn log_mass(f: &Lattice, reading: &[Segment]) -> f32 {
    let matched: Lattice = compose_log(f, &accept(reading));
    match matched.start() {
        None => f32::NEG_INFINITY,
        Some(start) => -shortest_distance(&matched, true).unwrap()[start as usize].value(),
    }
}

/// One path per distinct string. Determinization sums parallel explanations in LogWeight.
fn readings(mut f: Lattice) -> Lattice {
    rm_epsilon(&mut f).unwrap();
    let mut out: Lattice = determinize(&f).unwrap();
    top_sort(&mut out).expect("finite recordings have acyclic reading lattices");
    tr_sort(&mut out, ILabelCompare {});
    out
}

fn best_string(f: &Lattice) -> Option<Vec<Segment>> {
    // f has one path per reading and topologically ordered states. Break exact
    // ties lexicographically, including the empty suffix before any extension.
    let mut cost = vec![f32::INFINITY; f.num_states()];
    let mut next = vec![None; f.num_states()];
    for i in (0..f.num_states()).rev() {
        let state = i as StateId;
        if let Some(w) = f.final_weight(state).unwrap() {
            cost[i] = *w.value();
        }
        for tr in f.get_trs(state).unwrap().trs() {
            let candidate = tr.weight.value() + cost[tr.nextstate as usize];
            if candidate < cost[i] {
                cost[i] = candidate;
                next[i] = Some((tr.olabel, tr.nextstate));
            }
        }
    }
    let mut at = f.start()? as usize;
    if !cost[at].is_finite() {
        return None;
    }
    let mut verse = Vec::new();
    while let Some((label, to)) = next[at] {
        verse.push(Segment::from_label(label));
        at = to as usize;
    }
    Some(verse)
}

fn draw_seed(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut n = *state;
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

fn sample(f: &Lattice, rng: &mut u64) -> Vec<Segment> {
    let suffix = shortest_distance(f, true).unwrap();
    let mut at = f.start().expect("a memory always has a pronunciation");
    let mut spoken = Vec::new();
    loop {
        let total = *suffix[at as usize].value();
        let unit = ((draw_seed(rng) >> 11) as f64) / ((1_u64 << 53) as f64);
        let mut residual = unit;
        let arcs = f.get_trs(at).unwrap();
        let mut choice = None;
        for tr in arcs.trs() {
            residual -=
                ((total - tr.weight.value() - suffix[tr.nextstate as usize].value()) as f64).exp();
            if residual < 0.0 {
                choice = Some(tr);
                break;
            }
        }
        // Final weight occupies the rest of the unit interval. Allow rounding
        // of arc weights to leave a tiny residual in non-final states.
        match choice.or_else(|| {
            if f.final_weight(at).unwrap().is_none() {
                arcs.trs().last()
            } else {
                None
            }
        }) {
            None => break,
            Some(tr) => {
                spoken.push(Segment::from_label(tr.olabel));
                at = tr.nextstate;
            }
        }
    }
    spoken
}

/// Render a fresh voice at the source SNR. Adjacent surviving phones meet in
/// time, so a lost syllable occupies zero frames in the next performance.
pub fn recite(spoken: &[Segment]) -> PhonemeLattice {
    let mut nodes = vec![LatticeNode { frame_20ms: 0 }];
    let mut arcs = Vec::new();
    let mut frame = 0u16;
    for &s in spoken {
        let p = s.phone;
        let prosody = match p {
            Phone::WordBreak => ArcProsody::zero_word_break(),
            Phone::PhraseBreak => ArcProsody {
                duration_ms: 160,
                ..ArcProsody::zero_word_break()
            },
            _ if s.stressed => ArcProsody {
                energy_db: -12.0,
                pitch_st: Some(3.0),
                ..ArcProsody::neutral_vowel(140)
            },
            _ if p.is_vowel() => ArcProsody::neutral_vowel(60),
            _ => ArcProsody::neutral_consonant(60, p.is_voiced()),
        };
        frame = frame
            .checked_add(prosody.duration_ms / 20)
            .expect("performance exceeds the 50 Hz lattice clock");
        let src = (nodes.len() - 1) as u16;
        nodes.push(LatticeNode { frame_20ms: frame });
        arcs.push(LatticeArc {
            src: NodeId(src),
            dst: NodeId(src + 1),
            phone: p,
            log_prob: 0.0,
            prosody,
        });
    }
    PhonemeLattice {
        aligned_paths: false,
        nodes,
        arcs,
        total_frames: frame,
        snr_db: 28.0,
        retained_mass: 1.0,
    }
}

/// Convert every acoustic hypothesis with its own span and posterior. Duration
/// is the audible stress cue in this voice. The decoder has no lexical metadata.
pub fn recording(heard: &PhonemeLattice) -> Lattice {
    let mut f = Lattice::new();
    for _ in &heard.nodes {
        f.add_state();
    }
    if heard.nodes.is_empty() || heard.retained_mass <= 0.0 {
        return f;
    }
    f.set_start(heard.start_node().0.into()).unwrap();
    f.set_final(heard.end_node().0.into(), -heard.retained_mass.ln())
        .unwrap();
    for arc in &heard.arcs {
        let mut s = Segment::plain(arc.phone);
        s.stressed = s.phone.is_vowel() && arc.prosody.duration_ms >= 100;
        f.add_tr(
            arc.src.0.into(),
            Tr::new(s.label(), s.label(), -arc.log_prob, arc.dst.0.into()),
        )
        .unwrap();
    }
    f
}

/// A single handover. Only `memory` goes into the next speaker.
pub struct Passage {
    pub spoken: Vec<Segment>,
    pub heard: PhonemeLattice,
    pub memory: Vec<Segment>,
}

impl Tradition {
    pub fn pass(&self, memory: &[Segment], channel: BandAttenuation, mut seed: u64) -> Passage {
        let spoken = sample(&readings(self.pronunciation(memory)), &mut seed);
        let heard = recite(&spoken).transmit_sampled(channel, draw_seed(&mut seed), None);
        let memory =
            best_string(&readings(self.hear(&recording(&heard)))).expect("listener has a reading");
        Passage {
            spoken,
            heard,
            memory,
        }
    }

    pub fn chain(
        &self,
        founder: &[Segment],
        generations: usize,
        channel: BandAttenuation,
        mut seed: u64,
    ) -> Vec<Passage> {
        let mut history: Vec<Passage> = Vec::with_capacity(generations);
        for _ in 0..generations {
            let memory = history.last().map_or(founder, |p| &p.memory[..]);
            history.push(self.pass(memory, channel, draw_seed(&mut seed)));
        }
        history
    }
}

/// Founding performances. Modern spelling, performance stresses, line breaks
/// and broad pre-dialect scores are editorial. See the source key in the notes.
pub struct Charm {
    pub title: &'static str,
    pub words: &'static str,
    pub score: &'static str,
}

pub const CORPUS: &[Charm] = &[
    Charm {
        title: "Жилочки",
        words: "Из каждой жилочки,\nиз каждой косточки.",
        score: "iskˈaʐdoj ʐˈɨlotɕkʲi\niskˈaʐdoj kˈostotɕkʲi",
    },
    Charm {
        title: "Четыре зари",
        words: "Заря Дарья, заря Марья,\nзаря Катерина, заря Маремьяна.",
        score: "zarʲˈa dˈarʲja zarʲˈa mˈarʲja\nzarʲˈa katʲerʲˈina zarʲˈa marʲemʲjˈana",
    },
    Charm {
        title: "Кочеток",
        words: "Кочеток серый,\nкочеток пёстрый.",
        score: "kotɕetˈok sʲˈѣrɨj\nkotɕetˈok pʲˈostrɨj",
    },
    Charm {
        title: "Оратай",
        words: "Едет Микула по чисту полю,\nорёт оратай во чистом поле.",
        score: "jˈѣdʲet³ mʲikˈula potɕˈistu pˈolʲu\norʲˈot³ orˈataj votɕˈistom pˈolʲe",
    },
    Charm {
        title: "Соловей",
        words: "Свищет-то Соловей по соловьему,\nкричит злодей-разбойник по звериному.",
        score:
            "svʲˈiɕːetto solovʲˈej posolovʲjˈemu\nkrʲitɕˈit³ zlodʲˈej razbˈojnʲik pozvʲerʲˈinomu",
    },
    Charm {
        title: "Садко",
        words: "Отрезал хлеба великой сукрой,\nа и солью насолил.",
        score: "otrʲˈezal xlʲˈѣba vʲelʲˈikoj sukrˈoj\nai sˈolʲju nasolʲˈil",
    },
    Charm {
        title: "Дождик",
        words: "Дождик, дождик, пуще!\nДам тебе я гущи.",
        score: "dˈoʐdʲik dˈoʐdʲik pˈuɕːe\ndˈam tʲebʲˈeja ɡˈuɕːi",
    },
];

/// A composed working couplet for the ridge crossing, alongside the
/// collected excerpts. Both affricates, both low back vowels, a dactylic close.
pub const RIDGE: Charm = Charm {
    title: "Чаша",
    words: "Чаша царицы,\nчаша под золотом.",
    score: "tɕˈaʂa tsarʲˈitsɨ\ntɕˈaʂa pod·zˈolotom",
};

#[derive(Debug, PartialEq, Eq)]
pub struct CharmLaw {
    /// One accentual grid per verse. Its prefix gives the pickups and inter-ictus
    /// intervals, and its suffix counts weak beats after the final ictus.
    pub beats: Vec<Vec<bool>>,
    pub resonance: Vec<Phone>,
    /// Repeated consonants immediately before syllable nuclei, in sounding order.
    pub alliteration: Vec<Phone>,
}

impl CharmLaw {
    pub fn measure(verse: &[Segment]) -> Self {
        use std::collections::BTreeMap;
        let mut beats = vec![Vec::new()];
        let mut resonance = Vec::new();
        let mut onsets = Vec::new();
        let mut counts = BTreeMap::new();
        let mut previous = None;
        for s in verse {
            if s.phone == Phone::PhraseBreak {
                beats.push(Vec::new());
            }
            if s.phone.is_vowel() {
                beats.last_mut().unwrap().push(s.stressed);
                if s.stressed {
                    resonance.push(s.phone);
                }
                if let Some(p) = previous {
                    onsets.push(p);
                    *counts.entry(p).or_insert(0usize) += 1;
                }
            }
            previous = (s.phone.is_segmental() && !s.phone.is_vowel()).then_some(s.phone);
        }
        onsets.retain(|p| counts[p] >= 2);
        Self {
            beats,
            resonance,
            alliteration: onsets,
        }
    }

    /// Apply the same law to the most likely audible string of a fresh recording.
    pub fn heard_in(&self, field: &PhonemeLattice) -> bool {
        best_string(&readings(recording(field))).is_some_and(|verse| self.works(&verse))
    }

    pub fn works(&self, performance: &[Segment]) -> bool {
        *self == Self::measure(performance)
    }
}

/// Weighted hypotheses over ancestral phone sequences. Each distinct sequence
/// has one accepting path, even when several histories produced the same sound.
pub struct Antecedents(Lattice);

impl Antecedents {
    /// Independent recordings' likelihoods multiply on identical proto-strings.
    pub fn common(&self, other: &Self) -> Self {
        // Composition of two acceptors is their weighted intersection.
        Self(readings(compose_log(&self.0, &other.0)))
    }

    /// Marginalize lexical analyses only after comparing the two branches.
    pub fn phones(&self) -> ProtoForms {
        let audible = phone_map(alphabet().into_iter().map(|s| (s, s.surface(s.phone))));
        ProtoForms(readings(apply(&self.0, &audible)))
    }
}

pub struct ProtoForms(Lattice);

impl ProtoForms {
    pub fn most_likely(&self) -> Option<Vec<Segment>> {
        best_string(&self.0)
    }

    /// Posterior under a flat prior on admitted, annotated proto-strings.
    pub fn support(&self, verse: &[Segment]) -> f32 {
        let Some(start) = self.0.start() else {
            return 0.0;
        };
        let normalizer = shortest_distance(&self.0, true).unwrap();
        let audible: Vec<_> = verse.iter().map(|s| s.surface(s.phone)).collect();
        (log_mass(&self.0, &audible) + normalizer[start as usize].value())
            .exp()
            .min(1.0)
    }
}

fn proto_phone(s: Segment) -> bool {
    use Phone::*;
    !matches!(
        s.phone,
        OpenO | TurnA | Schwa | NearI | Gamma | W | RApprox | Dz | Dzh | Noise
    )
}

impl Tradition {
    /// Work back from a field recording, through G speaker cascades and the G-1
    /// intervening valley ears. Interior acoustic innovations outside these
    /// correspondences can leave two recordings with no common reading.
    pub fn ancestors(
        &self,
        heard: &PhonemeLattice,
        generations: std::num::NonZeroUsize,
    ) -> Antecedents {
        let mut ear_inverse = self.ear.clone();
        invert(&mut ear_inverse);
        tr_sort(&mut ear_inverse, ILabelCompare {});
        let mut f = recording(heard);
        for step in 0..generations.get() {
            if step > 0 {
                f = apply(&f, &ear_inverse);
            }
            for inverse in &self.inverse {
                f = apply(&f, inverse);
            }
            // Sum histories before the next composition. Unshared ancestral
            // markings cannot be heard and die at the intervening ear inverse.
            f = readings(f);
        }
        let canonical = phone_map(
            alphabet()
                .into_iter()
                .filter(|&s| proto_phone(s))
                .map(|s| (s, s)),
        );
        Antecedents(readings(apply(&f, &canonical)))
    }
}
