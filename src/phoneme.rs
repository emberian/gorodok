//! Weighted 50 Hz IPA phoneme lattices, CTC posterior extraction, acoustic channel
//! degradation, community sound-change transduction, and Russian prosodic/metrical scansion.
//!
//! Grounded in ZIPA's 50 Hz CR-CTC output geometry (Zhu et al., ACL 2025, arXiv:2505.23170)
//! and Russian articulatory phonetics (hard/soft consonant opposition, vowel reduction,
//! and Bryzgunova intonation contours).

use crate::hash::Hasher;
use std::collections::BTreeMap;
use std::fmt;

/// Canonical IPA phones and prosodic boundary symbols carried on lattice arcs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum Phone {
    // Hard/soft paired Russian consonants
    P = 1,
    Pj,
    B,
    Bj,
    T,
    Tj,
    D,
    Dj,
    K,
    Kj,
    G,
    Gj,
    F,
    Fj,
    V,
    Vj,
    S,
    Sj,
    Z,
    Zj,
    X,
    Xj,
    M,
    Mj,
    N,
    Nj,
    L,
    Lj,
    R,
    Rj,
    // Unpaired hard & soft Russian sibilants / affricates / approximants
    Sh,    // ʂ (ш)
    Zh,    // ʐ (ж)
    Ts,    // ts (ц)
    Shch,  // ɕː (щ)
    Ch,    // tɕ (ч)
    J,     // j (й)
    // Dialectal & L2 consonant allophones
    Gamma, // ɣ (Southern Russian fricative г / voiced х)
    Dz,    // dz (voiced assimilation of ц)
    Dzh,   // dʑ (voiced assimilation of ч)
    W,     // w / bilabial L2 substitute
    RApprox, // ɹ (English rhotic L2 substitute)
    // Full & reduced Russian / dialectal vowels
    A,     // a (stressed а/я)
    O,     // o (stressed о/ё)
    OpenO, // ɔ (Northern оканье unstressed о)
    U,     // u (у/ю)
    E,     // e (stressed е after soft)
    Eps,   // ɛ (stressed э / е after hard)
    I,     // i (и)
    Y,     // ɨ (ы)
    TurnA, // ɐ (first-pretonic / initial unstressed о/а in аканье)
    Schwa, // ə (non-first-pretonic / posttonic reduced vowel)
    NearI, // ɪ (unstressed е/я/а after soft in иканье)
    // Prosodic boundaries & unintelligible noise
    WordBreak,   // # prosodic word boundary (clitics join host without WordBreak!)
    PhraseBreak, // || intonational phrase boundary / pause
    Noise,       // <unk> / masked acoustic burst under heavy attenuation
}

impl Phone {
    pub const ALL: &'static [Phone] = &[
        Phone::P, Phone::Pj, Phone::B, Phone::Bj, Phone::T, Phone::Tj, Phone::D, Phone::Dj,
        Phone::K, Phone::Kj, Phone::G, Phone::Gj, Phone::F, Phone::Fj, Phone::V, Phone::Vj,
        Phone::S, Phone::Sj, Phone::Z, Phone::Zj, Phone::X, Phone::Xj, Phone::M, Phone::Mj,
        Phone::N, Phone::Nj, Phone::L, Phone::Lj, Phone::R, Phone::Rj,
        Phone::Sh, Phone::Zh, Phone::Ts, Phone::Shch, Phone::Ch, Phone::J,
        Phone::Gamma, Phone::Dz, Phone::Dzh, Phone::W, Phone::RApprox,
        Phone::A, Phone::O, Phone::OpenO, Phone::U, Phone::E, Phone::Eps,
        Phone::I, Phone::Y, Phone::TurnA, Phone::Schwa, Phone::NearI,
        Phone::WordBreak, Phone::PhraseBreak, Phone::Noise,
    ];

    pub const CONSONANTS_AND_VOWELS: &'static [Phone] = &[
        Phone::P, Phone::Pj, Phone::B, Phone::Bj, Phone::T, Phone::Tj, Phone::D, Phone::Dj,
        Phone::K, Phone::Kj, Phone::G, Phone::Gj, Phone::F, Phone::Fj, Phone::V, Phone::Vj,
        Phone::S, Phone::Sj, Phone::Z, Phone::Zj, Phone::X, Phone::Xj, Phone::M, Phone::Mj,
        Phone::N, Phone::Nj, Phone::L, Phone::Lj, Phone::R, Phone::Rj,
        Phone::Sh, Phone::Zh, Phone::Ts, Phone::Shch, Phone::Ch, Phone::J,
        Phone::Gamma, Phone::Dz, Phone::Dzh, Phone::W, Phone::RApprox,
        Phone::A, Phone::O, Phone::OpenO, Phone::U, Phone::E, Phone::Eps,
        Phone::I, Phone::Y, Phone::TurnA, Phone::Schwa, Phone::NearI,
    ];

    pub fn ipa(self) -> &'static str {
        match self {
            Phone::P => "p",
            Phone::Pj => "pʲ",
            Phone::B => "b",
            Phone::Bj => "bʲ",
            Phone::T => "t",
            Phone::Tj => "tʲ",
            Phone::D => "d",
            Phone::Dj => "dʲ",
            Phone::K => "k",
            Phone::Kj => "kʲ",
            Phone::G => "ɡ",
            Phone::Gj => "ɡʲ",
            Phone::F => "f",
            Phone::Fj => "fʲ",
            Phone::V => "v",
            Phone::Vj => "vʲ",
            Phone::S => "s",
            Phone::Sj => "sʲ",
            Phone::Z => "z",
            Phone::Zj => "zʲ",
            Phone::X => "x",
            Phone::Xj => "xʲ",
            Phone::M => "m",
            Phone::Mj => "mʲ",
            Phone::N => "n",
            Phone::Nj => "nʲ",
            Phone::L => "l",
            Phone::Lj => "lʲ",
            Phone::R => "r",
            Phone::Rj => "rʲ",
            Phone::Sh => "ʂ",
            Phone::Zh => "ʐ",
            Phone::Ts => "ts",
            Phone::Shch => "ɕː",
            Phone::Ch => "tɕ",
            Phone::J => "j",
            Phone::Gamma => "ɣ",
            Phone::Dz => "dz",
            Phone::Dzh => "dʑ",
            Phone::W => "w",
            Phone::RApprox => "ɹ",
            Phone::A => "a",
            Phone::O => "o",
            Phone::OpenO => "ɔ",
            Phone::U => "u",
            Phone::E => "e",
            Phone::Eps => "ɛ",
            Phone::I => "i",
            Phone::Y => "ɨ",
            Phone::TurnA => "ɐ",
            Phone::Schwa => "ə",
            Phone::NearI => "ɪ",
            Phone::WordBreak => " ",
            Phone::PhraseBreak => " ‖ ",
            Phone::Noise => "◌",
        }
    }

    pub fn is_vowel(self) -> bool {
        matches!(
            self,
            Phone::A
                | Phone::O
                | Phone::OpenO
                | Phone::U
                | Phone::E
                | Phone::Eps
                | Phone::I
                | Phone::Y
                | Phone::TurnA
                | Phone::Schwa
                | Phone::NearI
        )
    }

    pub fn is_boundary(self) -> bool {
        matches!(self, Phone::WordBreak | Phone::PhraseBreak)
    }

    pub fn is_segmental(self) -> bool {
        !self.is_boundary() && self != Phone::Noise
    }

    pub fn is_palatalized(self) -> bool {
        matches!(
            self,
            Phone::Pj
                | Phone::Bj
                | Phone::Tj
                | Phone::Dj
                | Phone::Kj
                | Phone::Gj
                | Phone::Fj
                | Phone::Vj
                | Phone::Sj
                | Phone::Zj
                | Phone::Xj
                | Phone::Mj
                | Phone::Nj
                | Phone::Lj
                | Phone::Rj
                | Phone::Shch
                | Phone::Ch
                | Phone::J
                | Phone::Dzh
        )
    }

    pub fn is_voiced(self) -> bool {
        if self.is_vowel() {
            return true;
        }
        matches!(
            self,
            Phone::B
                | Phone::Bj
                | Phone::D
                | Phone::Dj
                | Phone::G
                | Phone::Gj
                | Phone::V
                | Phone::Vj
                | Phone::Z
                | Phone::Zj
                | Phone::M
                | Phone::Mj
                | Phone::N
                | Phone::Nj
                | Phone::L
                | Phone::Lj
                | Phone::R
                | Phone::Rj
                | Phone::Zh
                | Phone::J
                | Phone::Gamma
                | Phone::Dz
                | Phone::Dzh
                | Phone::W
                | Phone::RApprox
        )
    }

    pub fn is_obstruent(self) -> bool {
        matches!(
            self,
            Phone::P
                | Phone::Pj
                | Phone::B
                | Phone::Bj
                | Phone::T
                | Phone::Tj
                | Phone::D
                | Phone::Dj
                | Phone::K
                | Phone::Kj
                | Phone::G
                | Phone::Gj
                | Phone::F
                | Phone::Fj
                | Phone::V
                | Phone::Vj
                | Phone::S
                | Phone::Sj
                | Phone::Z
                | Phone::Zj
                | Phone::X
                | Phone::Xj
                | Phone::Sh
                | Phone::Zh
                | Phone::Ts
                | Phone::Shch
                | Phone::Ch
                | Phone::Gamma
                | Phone::Dz
                | Phone::Dzh
        )
    }

    /// High-frequency spectral energy vulnerability under wall/shutter low-pass muffling:
    /// sibilants, fricatives, bursts, and palatalization F2 transitions lose SNR fastest.
    pub fn high_freq_sensitivity(self) -> f32 {
        match self {
            Phone::S | Phone::Sj | Phone::Sh | Phone::Shch | Phone::Ts | Phone::Ch | Phone::F | Phone::Fj => 1.0,
            Phone::Z | Phone::Zj | Phone::Zh | Phone::X | Phone::Xj | Phone::Dz | Phone::Dzh => 0.85,
            p if p.is_palatalized() => 0.75,
            Phone::P | Phone::T | Phone::K => 0.65,
            Phone::B | Phone::D | Phone::G | Phone::V | Phone::Gamma => 0.50,
            p if p.is_vowel() => 0.25,
            _ => 0.35,
        }
    }

    pub fn hard_counterpart(self) -> Phone {
        match self {
            Phone::Pj => Phone::P,
            Phone::Bj => Phone::B,
            Phone::Tj => Phone::T,
            Phone::Dj => Phone::D,
            Phone::Kj => Phone::K,
            Phone::Gj => Phone::G,
            Phone::Fj => Phone::F,
            Phone::Vj => Phone::V,
            Phone::Sj => Phone::S,
            Phone::Zj => Phone::Z,
            Phone::Xj => Phone::X,
            Phone::Mj => Phone::M,
            Phone::Nj => Phone::N,
            Phone::Lj => Phone::L,
            Phone::Rj => Phone::R,
            other => other,
        }
    }

    pub fn soft_counterpart(self) -> Phone {
        match self {
            Phone::P => Phone::Pj,
            Phone::B => Phone::Bj,
            Phone::T => Phone::Tj,
            Phone::D => Phone::Dj,
            Phone::K => Phone::Kj,
            Phone::G => Phone::Gj,
            Phone::F => Phone::Fj,
            Phone::V => Phone::Vj,
            Phone::S => Phone::Sj,
            Phone::Z => Phone::Zj,
            Phone::X => Phone::Xj,
            Phone::M => Phone::Mj,
            Phone::N => Phone::Nj,
            Phone::L => Phone::Lj,
            Phone::R => Phone::Rj,
            other => other,
        }
    }

    pub fn devoiced(self) -> Phone {
        match self {
            Phone::B => Phone::P,
            Phone::Bj => Phone::Pj,
            Phone::D => Phone::T,
            Phone::Dj => Phone::Tj,
            Phone::G => Phone::K,
            Phone::Gj => Phone::Kj,
            Phone::V => Phone::F,
            Phone::Vj => Phone::Fj,
            Phone::Z => Phone::S,
            Phone::Zj => Phone::Sj,
            Phone::Zh => Phone::Sh,
            Phone::Gamma => Phone::X,
            Phone::Dz => Phone::Ts,
            Phone::Dzh => Phone::Ch,
            other => other,
        }
    }

    pub fn voiced_obstruent(self) -> Phone {
        match self {
            Phone::P => Phone::B,
            Phone::Pj => Phone::Bj,
            Phone::T => Phone::D,
            Phone::Tj => Phone::Dj,
            Phone::K => Phone::G,
            Phone::Kj => Phone::Gj,
            Phone::F => Phone::V,
            Phone::Fj => Phone::Vj,
            Phone::S => Phone::Z,
            Phone::Sj => Phone::Zj,
            Phone::Sh => Phone::Zh,
            Phone::X => Phone::Gamma,
            Phone::Ts => Phone::Dz,
            Phone::Ch => Phone::Dzh,
            other => other,
        }
    }

    /// Fullness of a vowel realization in [-1.0, +1.0]: +1.0 for unreduced stressed-quality
    /// vowels (`o, e, ɛ, a`), negative for reduced vowels (`ɐ, ə, ɪ`), 0.0 for `i, ɨ, u`
    /// whose quality is stable across Russian stress positions.
    pub fn vowel_fullness_index(self) -> f32 {
        match self {
            Phone::O | Phone::E | Phone::Eps | Phone::A => 1.0,
            Phone::OpenO => 0.45,
            Phone::TurnA => -0.65,
            Phone::NearI => -0.75,
            Phone::Schwa => -1.0,
            _ => 0.0,
        }
    }

    /// Continuous articulatory distance in `[0.0, 1.0]` (matching the geometry of
    /// `Drussky/Pronunciation/PhoneSet.swift` and PanPhon feature distances).
    pub fn articulatory_distance(self, other: Phone) -> f32 {
        if self == other {
            return 0.0;
        }
        if self.is_boundary() || other.is_boundary() {
            return if self.is_boundary() && other.is_boundary() {
                0.25
            } else {
                1.0
            };
        }
        if self == Phone::Noise || other == Phone::Noise {
            return 0.65;
        }
        let va = self.is_vowel();
        let vb = other.is_vowel();
        if va != vb {
            return if self == Phone::J || other == Phone::J || self == Phone::W || other == Phone::W {
                0.65
            } else {
                1.0
            };
        }
        if va {
            let (ha, ba, ra) = vowel_coords(self);
            let (hb, bb, rb) = vowel_coords(other);
            let d = 0.12
                + 0.48 * (ha - hb).abs()
                + 0.48 * (ba - bb).abs()
                + if ra != rb { 0.15 } else { 0.0 };
            return d.min(1.0);
        }
        let base_a = self.hard_counterpart();
        let base_b = other.hard_counterpart();
        if base_a == base_b {
            return 0.28; // Differ solely in palatalization (e.g. t vs tʲ)
        }
        let (pa, ma) = consonant_coords(base_a);
        let (pb, mb) = consonant_coords(base_b);
        let voice_pen = if self.is_voiced() != other.is_voiced() {
            0.16
        } else {
            0.0
        };
        let pal_pen = if self.is_palatalized() != other.is_palatalized() {
            0.12
        } else {
            0.0
        };
        (0.18 + 0.42 * (pa - pb).abs() + 0.40 * (ma - mb).abs() + voice_pen + pal_pen).min(1.0)
    }
}

fn vowel_coords(p: Phone) -> (f32, f32, bool) {
    // (height 0=low..1=high, backness 0=front..1=back, rounded)
    match p {
        Phone::I => (1.0, 0.0, false),
        Phone::NearI => (0.85, 0.15, false),
        Phone::Y => (1.0, 0.58, false),
        Phone::U => (1.0, 1.0, true),
        Phone::E => (0.65, 0.06, false),
        Phone::Eps => (0.50, 0.12, false),
        Phone::Schwa => (0.50, 0.50, false),
        Phone::O => (0.62, 1.0, true),
        Phone::OpenO => (0.44, 0.95, true),
        Phone::TurnA => (0.32, 0.52, false),
        Phone::A => (0.0, 0.45, false),
        _ => (0.5, 0.5, false),
    }
}

fn consonant_coords(p: Phone) -> (f32, f32) {
    // (place 0=bilabial..1=glottal/uvular, manner 0=stop..1=glide)
    match p {
        Phone::P | Phone::B => (0.0, 0.0),
        Phone::M => (0.0, 0.75),
        Phone::W => (0.05, 1.0),
        Phone::F | Phone::V => (0.12, 0.50),
        Phone::T | Phone::D => (0.30, 0.0),
        Phone::Ts | Phone::Dz => (0.32, 0.25),
        Phone::S | Phone::Z => (0.32, 0.50),
        Phone::N => (0.30, 0.75),
        Phone::L => (0.33, 0.90),
        Phone::R => (0.36, 0.85),
        Phone::RApprox => (0.40, 0.95),
        Phone::Sh | Phone::Zh => (0.46, 0.50),
        Phone::Shch => (0.56, 0.50),
        Phone::Ch | Phone::Dzh => (0.56, 0.25),
        Phone::J => (0.66, 1.0),
        Phone::K | Phone::G => (0.80, 0.0),
        Phone::X | Phone::Gamma => (0.84, 0.50),
        _ => (0.5, 0.5),
    }
}

impl fmt::Display for Phone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.ipa())
    }
}

/// Numerically stable log-semiring addition: `ln(exp(a) + exp(b))`.
#[inline]
pub fn log_sum_exp(a: f32, b: f32) -> f32 {
    if a == f32::NEG_INFINITY {
        return b;
    }
    if b == f32::NEG_INFINITY {
        return a;
    }
    let m = a.max(b);
    m + ((a - m).exp() + (b - m).exp()).ln()
}

/// Node identifier in a `PhonemeLattice` (`0 .. nodes.len()`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NodeId(pub u16);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LatticeNode {
    /// Time offset from speech onset in 20 ms frames (50 frames/s, matching ZIPA CTC).
    pub frame_20ms: u16,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ArcProsody {
    /// Segment duration in milliseconds.
    pub duration_ms: u16,
    /// Peak vowel-band energy in dBFS (300-3000 Hz).
    pub energy_db: f32,
    /// Median fundamental frequency in semitones relative to the speaker's baseline (`None` if unvoiced).
    pub pitch_st: Option<f32>,
    /// Pitch movement (end minus start, in semitones) across this phone's span (carries IK-1 / IK-2 / IK-3).
    pub pitch_slope_st: f32,
}

impl ArcProsody {
    pub fn neutral_vowel(duration_ms: u16) -> Self {
        Self {
            duration_ms,
            energy_db: -18.0,
            pitch_st: Some(0.0),
            pitch_slope_st: -0.4,
        }
    }

    pub fn neutral_consonant(duration_ms: u16, voiced: bool) -> Self {
        Self {
            duration_ms,
            energy_db: if voiced { -24.0 } else { -30.0 },
            pitch_st: if voiced { Some(-0.5) } else { None },
            pitch_slope_st: 0.0,
        }
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.u16(self.duration_ms);
        h.f32_canon(self.energy_db);
        match self.pitch_st {
            Some(p) => {
                h.u8(1);
                h.f32_canon(p);
            }
            None => h.u8(0),
        }
        h.f32_canon(self.pitch_slope_st);
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct LatticeArc {
    pub src: NodeId,
    pub dst: NodeId,
    pub phone: Phone,
    /// Log transition weight in nats (`<= 0.0` when outgoing arcs from `src` are locally normalized).
    pub log_prob: f32,
    pub prosody: ArcProsody,
}

impl LatticeArc {
    pub fn hash_into(&self, h: &mut Hasher) {
        h.u16(self.src.0);
        h.u16(self.dst.0);
        h.u8(self.phone as u8);
        h.f32_canon(self.log_prob);
        self.prosody.hash_into(h);
    }
}

/// Weighted directed acyclic phoneme lattice over 20 ms frames.
#[derive(Clone, PartialEq, Debug)]
pub struct PhonemeLattice {
    pub nodes: Vec<LatticeNode>,
    pub arcs: Vec<LatticeArc>,
    pub total_frames: u16,
    pub snr_db: f32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LatticeError {
    TooFewNodes,
    NonMonotoneFrames { prev: u16, curr: u16 },
    OutOfBoundsNode(NodeId),
    NonTopologicalArc { src: NodeId, dst: NodeId },
    InvalidLogProb(usize),
    DisconnectedEndNode,
}

impl PhonemeLattice {
    /// Validates topological acyclicity, monotone 20 ms timestamps, finite weights, and start-to-end reachability.
    pub fn validate(&self) -> Result<(), LatticeError> {
        if self.nodes.len() < 2 {
            return Err(LatticeError::TooFewNodes);
        }
        for w in self.nodes.windows(2) {
            if w[1].frame_20ms < w[0].frame_20ms {
                return Err(LatticeError::NonMonotoneFrames {
                    prev: w[0].frame_20ms,
                    curr: w[1].frame_20ms,
                });
            }
        }
        let n = self.nodes.len() as u16;
        for (idx, a) in self.arcs.iter().enumerate() {
            if a.src.0 >= n {
                return Err(LatticeError::OutOfBoundsNode(a.src));
            }
            if a.dst.0 >= n {
                return Err(LatticeError::OutOfBoundsNode(a.dst));
            }
            if a.src.0 >= a.dst.0 {
                return Err(LatticeError::NonTopologicalArc {
                    src: a.src,
                    dst: a.dst,
                });
            }
            if !a.log_prob.is_finite() {
                return Err(LatticeError::InvalidLogProb(idx));
            }
        }
        let fwd = self.forward_scores();
        if fwd[self.nodes.len() - 1] == f32::NEG_INFINITY {
            return Err(LatticeError::DisconnectedEndNode);
        }
        Ok(())
    }

    pub fn start_node(&self) -> NodeId {
        NodeId(0)
    }

    pub fn end_node(&self) -> NodeId {
        NodeId((self.nodes.len() - 1) as u16)
    }

    /// Approximate in-memory byte footprint of this lattice.
    pub fn approx_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.nodes.len() * std::mem::size_of::<LatticeNode>()
            + self.arcs.len() * std::mem::size_of::<LatticeArc>()
    }

    pub fn hash_into(&self, h: &mut Hasher) {
        h.u32(self.nodes.len() as u32);
        for nd in &self.nodes {
            h.u16(nd.frame_20ms);
        }
        h.u32(self.arcs.len() as u32);
        for arc in &self.arcs {
            arc.hash_into(h);
        }
        h.u16(self.total_frames);
        h.f32_canon(self.snr_db);
    }

    /// Locally normalizes outgoing arc log-probabilities at every non-terminal node so
    /// `sum_{a: src=u} exp(a.log_prob) == 1.0`, merging duplicate `(src, dst, phone)` arcs
    /// via log-sum-exp and prosody expectation.
    pub fn normalize_locally(&mut self) {
        self.merge_parallel_arcs();
        let n = self.nodes.len();
        let mut z = vec![f32::NEG_INFINITY; n];
        for a in &self.arcs {
            let u = a.src.0 as usize;
            z[u] = log_sum_exp(z[u], a.log_prob);
        }
        for a in &mut self.arcs {
            let denom = z[a.src.0 as usize];
            if denom > f32::NEG_INFINITY {
                a.log_prob -= denom;
            }
        }
        self.sort_arcs();
    }

    pub fn merge_parallel_arcs(&mut self) {
        let mut grouped: BTreeMap<(u16, u16, Phone), (f32, f32, ArcProsody)> = BTreeMap::new();
        for a in self.arcs.drain(..) {
            let key = (a.src.0, a.dst.0, a.phone);
            grouped
                .entry(key)
                .and_modify(|(lp, best_lp, pros)| {
                    if a.log_prob > *best_lp {
                        *best_lp = a.log_prob;
                        *pros = a.prosody;
                    }
                    *lp = log_sum_exp(*lp, a.log_prob);
                })
                .or_insert((a.log_prob, a.log_prob, a.prosody));
        }
        self.arcs = grouped
            .into_iter()
            .map(|((s, d, phone), (log_prob, _, prosody))| LatticeArc {
                src: NodeId(s),
                dst: NodeId(d),
                phone,
                log_prob,
                prosody,
            })
            .collect();
        self.sort_arcs();
    }

    pub fn sort_arcs(&mut self) {
        self.arcs.sort_by(|a, b| {
            a.src
                .cmp(&b.src)
                .then_with(|| a.dst.cmp(&b.dst))
                .then_with(|| b.log_prob.total_cmp(&a.log_prob))
                .then_with(|| a.phone.cmp(&b.phone))
        });
    }

    /// Forward log-semiring path sums `alpha[v]` from `NodeId(0)`.
    pub fn forward_scores(&self) -> Vec<f32> {
        let n = self.nodes.len();
        let mut alpha = vec![f32::NEG_INFINITY; n];
        if n == 0 {
            return alpha;
        }
        alpha[0] = 0.0;
        let mut by_src: Vec<Vec<&LatticeArc>> = vec![Vec::new(); n];
        for a in &self.arcs {
            if (a.src.0 as usize) < n {
                by_src[a.src.0 as usize].push(a);
            }
        }
        for u in 0..n {
            let au = alpha[u];
            if au == f32::NEG_INFINITY {
                continue;
            }
            for a in &by_src[u] {
                let v = a.dst.0 as usize;
                if v > u && v < n {
                    alpha[v] = log_sum_exp(alpha[v], au + a.log_prob);
                }
            }
        }
        alpha
    }

    /// Backward log-semiring path sums `beta[u]` to `end_node()`.
    pub fn backward_scores(&self) -> Vec<f32> {
        let n = self.nodes.len();
        let mut beta = vec![f32::NEG_INFINITY; n];
        if n == 0 {
            return beta;
        }
        beta[n - 1] = 0.0;
        let mut by_src: Vec<Vec<&LatticeArc>> = vec![Vec::new(); n];
        for a in &self.arcs {
            if (a.src.0 as usize) < n {
                by_src[a.src.0 as usize].push(a);
            }
        }
        for u in (0..n.saturating_sub(1)).rev() {
            let mut acc = f32::NEG_INFINITY;
            for a in &by_src[u] {
                let v = a.dst.0 as usize;
                if v > u && v < n && beta[v] > f32::NEG_INFINITY {
                    acc = log_sum_exp(acc, a.log_prob + beta[v]);
                }
            }
            beta[u] = acc;
        }
        beta
    }

    /// Marginal posterior probability `P(arc | lattice) in [0.0, 1.0]` for every arc via forward-backward.
    pub fn arc_posteriors(&self) -> Vec<f32> {
        let alpha = self.forward_scores();
        let beta = self.backward_scores();
        let total = *alpha.last().unwrap_or(&f32::NEG_INFINITY);
        if total == f32::NEG_INFINITY {
            return vec![0.0; self.arcs.len()];
        }
        self.arcs
            .iter()
            .map(|a| {
                let u = a.src.0 as usize;
                let v = a.dst.0 as usize;
                if alpha[u] == f32::NEG_INFINITY || beta[v] == f32::NEG_INFINITY {
                    0.0
                } else {
                    (alpha[u] + a.log_prob + beta[v] - total).exp().clamp(0.0, 1.0)
                }
            })
            .collect()
    }

    /// Highest-posterior (Viterbi) path of arcs from start to end, with total path log-probability.
    pub fn viterbi_best_path(&self) -> Option<(f32, Vec<LatticeArc>)> {
        let n = self.nodes.len();
        if n < 2 {
            return None;
        }
        let mut best = vec![f32::NEG_INFINITY; n];
        let mut back: Vec<Option<usize>> = vec![None; n];
        best[0] = 0.0;
        for (idx, a) in self.arcs.iter().enumerate() {
            let u = a.src.0 as usize;
            let v = a.dst.0 as usize;
            if u < v && v < n && best[u] > f32::NEG_INFINITY {
                let cand = best[u] + a.log_prob;
                if cand > best[v] {
                    best[v] = cand;
                    back[v] = Some(idx);
                }
            }
        }
        let total = best[n - 1];
        if total == f32::NEG_INFINITY {
            return None;
        }
        let mut path = Vec::new();
        let mut cur = n - 1;
        while cur > 0 {
            let idx = back[cur]?;
            let arc = self.arcs[idx].clone();
            cur = arc.src.0 as usize;
            path.push(arc);
        }
        path.reverse();
        Some((total, path))
    }

    /// Renders the 1-best IPA string strictly for human debugging/inspection (never stored as world truth).
    pub fn debug_best_ipa(&self) -> String {
        match self.viterbi_best_path() {
            Some((_, arcs)) => arcs.into_iter().map(|a| a.phone.ipa()).collect::<String>(),
            None => String::new(),
        }
    }

    /// Computes exact total log-probability assigned by this lattice to a specific `Phone` sequence
    /// (summing over all aligned node paths in the log semiring).
    pub fn sequence_log_prob(&self, target: &[Phone]) -> f32 {
        let n = self.nodes.len();
        let m = target.len();
        if n == 0 {
            return f32::NEG_INFINITY;
        }
        // dp[u][k] = log-prob of reaching lattice node u having emitted target[0..k]
        // (WordBreak arcs in the lattice may be matched explicitly if in `target` or skipped if target omits breaks).
        let skip_breaks = !target.iter().any(|p| p.is_boundary());
        let mut dp = vec![vec![f32::NEG_INFINITY; m + 1]; n];
        dp[0][0] = 0.0;
        let mut by_src: Vec<Vec<&LatticeArc>> = vec![Vec::new(); n];
        for a in &self.arcs {
            by_src[a.src.0 as usize].push(a);
        }
        for u in 0..n {
            for k in 0..=m {
                let cur = dp[u][k];
                if cur == f32::NEG_INFINITY {
                    continue;
                }
                for a in &by_src[u] {
                    let v = a.dst.0 as usize;
                    if skip_breaks && a.phone.is_boundary() {
                        dp[v][k] = log_sum_exp(dp[v][k], cur + a.log_prob);
                    } else if k < m && a.phone == target[k] {
                        dp[v][k + 1] = log_sum_exp(dp[v][k + 1], cur + a.log_prob);
                    }
                }
            }
        }
        let total_mass = *self.forward_scores().last().unwrap_or(&0.0);
        dp[n - 1][m] - total_mass
    }

    /// Constructs a pruned `PhonemeLattice` from a 50 Hz CTC log-posterior matrix (`frames × vocab`,
    /// where column `0` is the CTC blank symbol and `vocab[k - 1]` is the `Phone` for column `k >= 1`),
    /// together with optional per-frame `(energy_db, pitch_st)` acoustic tracks.
    ///
    /// Consecutive frames dominated by the same non-blank token are grouped into contiguous
    /// acoustic segment windows while retaining all competing phone hypotheses within `beam_nats`
    /// of the segment's best non-blank phone score—preserving the vowel-reduction, palatalization,
    /// and dialectal alternatives that greedy CTC decoding erases (Zhu et al. 2025 §7).
    pub fn from_ctc_posteriors(
        log_probs: &[f32],
        frames: usize,
        vocab: &[Phone],
        frame_acoustics: Option<&[(f32, Option<f32>)]>,
        beam_nats: f32,
        snr_db: f32,
    ) -> Self {
        let stride = vocab.len() + 1; // col 0 = blank
        assert_eq!(log_probs.len(), frames * stride);

        // Identify contiguous non-blank emission islands separated by blank peaks or argmax changes.
        #[derive(Clone, Debug)]
        struct Span {
            start: usize,
            end: usize, // exclusive
        }
        let mut spans: Vec<Span> = Vec::new();
        let mut t = 0usize;
        while t < frames {
            let row = &log_probs[t * stride..(t + 1) * stride];
            let blank_lp = row[0];
            let (best_k, best_nonblank_lp) = (1..stride)
                .map(|k| (k, row[k]))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap_or((0, f32::NEG_INFINITY));
            // Skip pure-blank frames where blank strongly dominates all phones.
            if best_k == 0 || blank_lp > best_nonblank_lp + 1.25 {
                // Long silence (>= 8 frames = 160 ms) between speech islands emits a WordBreak / PhraseBreak span.
                let sil_start = t;
                while t < frames {
                    let r = &log_probs[t * stride..(t + 1) * stride];
                    let b = r[0];
                    let nb = (1..stride).map(|k| r[k]).fold(f32::NEG_INFINITY, f32::max);
                    if b > nb + 1.25 {
                        t += 1;
                    } else {
                        break;
                    }
                }
                if !spans.is_empty() && t < frames && (t - sil_start) >= 6 {
                    spans.push(Span {
                        start: sil_start,
                        end: t,
                    });
                }
                continue;
            }
            let seg_start = t;
            t += 1;
            while t < frames {
                let r = &log_probs[t * stride..(t + 1) * stride];
                let (k2, nb2) = (1..stride)
                    .map(|k| (k, r[k]))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap_or((0, f32::NEG_INFINITY));
                if k2 == best_k && r[0] <= nb2 + 1.25 {
                    t += 1;
                } else {
                    break;
                }
            }
            spans.push(Span {
                start: seg_start,
                end: t,
            });
        }

        if spans.is_empty() {
            return Self {
                nodes: vec![
                    LatticeNode { frame_20ms: 0 },
                    LatticeNode {
                        frame_20ms: frames.max(1) as u16,
                    },
                ],
                arcs: vec![LatticeArc {
                    src: NodeId(0),
                    dst: NodeId(1),
                    phone: Phone::Noise,
                    log_prob: 0.0,
                    prosody: ArcProsody::neutral_consonant((frames.max(1) * 20) as u16, false),
                }],
                total_frames: frames.max(1) as u16,
                snr_db,
            };
        }

        let mut nodes = Vec::with_capacity(spans.len() + 1);
        nodes.push(LatticeNode {
            frame_20ms: spans[0].start as u16,
        });
        for sp in &spans {
            nodes.push(LatticeNode {
                frame_20ms: sp.end as u16,
            });
        }

        let mut arcs = Vec::new();
        for (i, sp) in spans.iter().enumerate() {
            let src = NodeId(i as u16);
            let dst = NodeId((i + 1) as u16);
            let len_frames = (sp.end - sp.start).max(1);
            let dur_ms = (len_frames * 20) as u16;

            // Measure acoustic prosody over [sp.start .. sp.end].
            let (energy_db, pitch_st, pitch_slope_st) = if let Some(ac) = frame_acoustics {
                let slice = &ac[sp.start.min(ac.len())..sp.end.min(ac.len())];
                let e = slice
                    .iter()
                    .map(|x| x.0)
                    .fold(-60.0f32, f32::max);
                let mut voiced: Vec<f32> = slice.iter().filter_map(|x| x.1).collect();
                let slope = if voiced.len() >= 2 {
                    voiced[voiced.len() - 1] - voiced[0]
                } else {
                    0.0
                };
                voiced.sort_by(|a, b| a.total_cmp(b));
                let med = if voiced.is_empty() {
                    None
                } else {
                    Some(voiced[voiced.len() / 2])
                };
                (e, med, slope)
            } else {
                (-20.0, Some(0.0), 0.0)
            };

            // Check if this span was a silence pause.
            let avg_blank: f32 = (sp.start..sp.end)
                .map(|f| log_probs[f * stride])
                .sum::<f32>()
                / (len_frames as f32);
            let mut phone_scores: Vec<(Phone, f32)> = (1..stride)
                .map(|k| {
                    let sum_lp: f32 = (sp.start..sp.end)
                        .map(|f| log_probs[f * stride + k])
                        .sum();
                    (vocab[k - 1], sum_lp / (len_frames as f32))
                })
                .collect();
            phone_scores.sort_by(|a, b| b.1.total_cmp(&a.1));
            let top_lp = phone_scores[0].1;

            if avg_blank > top_lp + 1.25 && len_frames >= 6 {
                let brk = if len_frames >= 14 {
                    Phone::PhraseBreak
                } else {
                    Phone::WordBreak
                };
                arcs.push(LatticeArc {
                    src,
                    dst,
                    phone: brk,
                    log_prob: 0.0,
                    prosody: ArcProsody {
                        duration_ms: dur_ms,
                        energy_db: -55.0,
                        pitch_st: None,
                        pitch_slope_st: 0.0,
                    },
                });
                continue;
            }

            for &(ph, lp) in phone_scores.iter().take(6) {
                if top_lp - lp <= beam_nats {
                    arcs.push(LatticeArc {
                        src,
                        dst,
                        phone: ph,
                        log_prob: (lp - top_lp) * (len_frames as f32).min(3.0),
                        prosody: ArcProsody {
                            duration_ms: dur_ms,
                            energy_db,
                            pitch_st: if ph.is_voiced() { pitch_st } else { None },
                            pitch_slope_st: if ph.is_vowel() { pitch_slope_st } else { 0.0 },
                        },
                    });
                }
            }
        }

        let mut lat = Self {
            nodes,
            arcs,
            total_frames: frames as u16,
            snr_db,
        };
        lat.normalize_locally();
        lat
    }

    /// Transmits this lattice across a physical acoustic channel (`loss_db >= 0`, `muffled` for
    /// closed shutters/doors/walls) and optional listener/community sound-change transducer.
    ///
    /// Under attenuation and low-pass muffling:
    /// 1. High-frequency obstruents and palatalized consonants disperse posterior mass onto
    ///    articulatory neighbors (`articulatory_distance <= radius`), so e.g. `[tʲ]`/`[t]` or
    ///    `[s]`/`[ʂ]`/`[f]` become genuinely ambiguous through a shutter.
    /// 2. At very low SNR (`new_snr < 6 dB`), a `Phone::Noise` arc receives rising posterior mass
    ///    so heavily muffled speech degrades toward recognized uncertainty rather than confident
    ///    hallucination.
    pub fn transmit_channel(
        &self,
        loss_db: f32,
        muffled: bool,
        ear_shift: Option<&SoundChangeTransducer>,
    ) -> Self {
        let loss = loss_db.max(0.0);
        let new_snr = (self.snr_db - loss).max(-10.0);
        if loss < 1.0 && !muffled && ear_shift.is_none() {
            return self.clone();
        }

        let mut out_arcs: Vec<LatticeArc> = Vec::new();
        let radius = if muffled { 0.45 } else { 0.34 };
        let confusion_strength = ((loss / 24.0) + if muffled { 0.35 } else { 0.0 }).clamp(0.0, 0.92);

        for a in &self.arcs {
            let mut atten_pros = a.prosody;
            atten_pros.energy_db -= loss;
            if new_snr < 2.0 && muffled {
                // Extreme muffling degrades pitch contour precision slightly while keeping gross rise/fall.
                atten_pros.pitch_slope_st *= 0.75;
            }

            if !a.phone.is_segmental() || confusion_strength < 0.05 {
                out_arcs.push(LatticeArc {
                    prosody: atten_pros,
                    ..a.clone()
                });
                continue;
            }

            let sens = a.phone.high_freq_sensitivity();
            let stay_prob = (1.0 - confusion_strength * sens).clamp(0.14, 0.99);
            out_arcs.push(LatticeArc {
                src: a.src,
                dst: a.dst,
                phone: a.phone,
                log_prob: a.log_prob + stay_prob.ln(),
                prosody: atten_pros,
            });

            let leak_mass = 1.0 - stay_prob;
            let mut neighbors: Vec<(Phone, f32)> = Phone::CONSONANTS_AND_VOWELS
                .iter()
                .copied()
                .filter(|&q| q != a.phone)
                .filter_map(|q| {
                    let d = a.phone.articulatory_distance(q);
                    if d <= radius {
                        Some((q, (-4.0 * d).exp()))
                    } else {
                        None
                    }
                })
                .collect();
            neighbors.sort_by(|x, y| y.1.total_cmp(&x.1));
            neighbors.truncate(3);

            let z_nb: f32 = neighbors.iter().map(|x| x.1).sum();
            if z_nb > 0.0 {
                for (q, w) in neighbors {
                    let p_q = leak_mass * (w / z_nb);
                    if p_q > 0.015 {
                        out_arcs.push(LatticeArc {
                            src: a.src,
                            dst: a.dst,
                            phone: q,
                            log_prob: a.log_prob + p_q.ln(),
                            prosody: atten_pros,
                        });
                    }
                }
            }

            if new_snr < 6.0 {
                let noise_share = ((6.0 - new_snr) / 18.0).clamp(0.05, 0.75);
                out_arcs.push(LatticeArc {
                    src: a.src,
                    dst: a.dst,
                    phone: Phone::Noise,
                    log_prob: a.log_prob + noise_share.ln(),
                    prosody: ArcProsody {
                        pitch_st: None,
                        pitch_slope_st: 0.0,
                        ..atten_pros
                    },
                });
            }
        }

        let mut lat = Self {
            nodes: self.nodes.clone(),
            arcs: out_arcs,
            total_frames: self.total_frames,
            snr_db: new_snr,
        };
        lat.normalize_locally();
        if let Some(transducer) = ear_shift {
            transducer.apply(&lat)
        } else {
            lat
        }
    }

    /// Scans the syllable nuclei and prosodic contour directly off the phoneme lattice
    /// without converting to text, preserving Russian stress prominence and poetic metre.
    pub fn scan_metre(&self) -> MetreProfile {
        let posteriors = self.arc_posteriors();
        // Group vowel arcs by (src, dst) span to form posterior-weighted syllable slots.
        let mut span_vowels: BTreeMap<(u16, u16), Vec<(&LatticeArc, f32)>> = BTreeMap::new();
        for (arc, &post) in self.arcs.iter().zip(posteriors.iter()) {
            if arc.phone.is_vowel() && post >= 0.05 {
                span_vowels
                    .entry((arc.src.0, arc.dst.0))
                    .or_default()
                    .push((arc, post));
            }
        }

        let mut syllables: Vec<LatticeSyllable> = Vec::new();
        for ((src, dst), group) in span_vowels {
            let mass: f32 = group.iter().map(|x| x.1).sum();
            if mass < 0.20 {
                continue;
            }
            let norm = 1.0 / mass;
            let dur_ms = group
                .iter()
                .map(|(a, p)| (a.prosody.duration_ms as f32) * p * norm)
                .sum::<f32>();
            let energy_db = group
                .iter()
                .map(|(a, p)| a.prosody.energy_db * p * norm)
                .sum::<f32>();
            let fullness = group
                .iter()
                .map(|(a, p)| a.phone.vowel_fullness_index() * p * norm)
                .sum::<f32>();
            let mut pitch_sum = 0.0f32;
            let mut pitch_w = 0.0f32;
            let mut slope_sum = 0.0f32;
            for (a, p) in &group {
                slope_sum += a.prosody.pitch_slope_st * (*p) * norm;
                if let Some(st) = a.prosody.pitch_st {
                    pitch_sum += st * (*p);
                    pitch_w += *p;
                }
            }
            let pitch_st = if pitch_w > 0.05 {
                Some(pitch_sum / pitch_w)
            } else {
                None
            };
            syllables.push(LatticeSyllable {
                start_frame: self.nodes[src as usize].frame_20ms,
                end_frame: self.nodes[dst as usize].frame_20ms,
                duration_ms: dur_ms,
                energy_db,
                pitch_st,
                pitch_slope_st: slope_sum,
                vowel_fullness: fullness,
                prominence: 0.0,
            });
        }

        // Compute utterance-normalized prominence combining duration, loudness, pitch excursion,
        // and Russian vowel fullness (matching Drussky's Prosody.measure cue weights!).
        if syllables.len() == 1 {
            syllables[0].prominence = 1.0;
        } else if syllables.len() >= 2 {
            let z_dur = z_score(&syllables.iter().map(|s| s.duration_ms.max(20.0).ln()).collect::<Vec<_>>());
            let z_loud = z_score(&syllables.iter().map(|s| s.energy_db).collect::<Vec<_>>());
            let z_pitch = z_score(
                &syllables
                    .iter()
                    .map(|s| s.pitch_st.unwrap_or(0.0).abs())
                    .collect::<Vec<_>>(),
            );
            let raw: Vec<f32> = (0..syllables.len())
                .map(|k| 0.5 * (z_dur[k] + z_loud[k] + 0.5 * z_pitch[k]) + 1.5 * syllables[k].vowel_fullness)
                .collect();
            let lo = raw.iter().copied().fold(f32::INFINITY, f32::min);
            let hi = raw.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let span = (hi - lo).max(1e-4);
            for (s, r) in syllables.iter_mut().zip(raw.into_iter()) {
                s.prominence = ((r - lo) / span).clamp(0.0, 1.0);
            }
        }

        let (best_foot, foot_regularity) = score_russian_metre(&syllables);
        let intonation = classify_intonation(&syllables);

        MetreProfile {
            syllables,
            best_foot,
            foot_regularity,
            intonation,
        }
    }
}

fn z_score(xs: &[f32]) -> Vec<f32> {
    if xs.len() < 2 {
        return vec![0.0; xs.len()];
    }
    let mean = xs.iter().sum::<f32>() / (xs.len() as f32);
    let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / (xs.len() as f32);
    let sd = var.sqrt().max(1e-3);
    xs.iter().map(|x| (x - mean) / sd).collect()
}

/// Classical Russian syllabo-tonic feet plus accentual verse (*дольник*).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PoeticFoot {
    /// Хорей (`— ◡`, period 2, offset 0)
    Trochee,
    /// Ямб (`◡ —`, period 2, offset 1)
    Iamb,
    /// Дактиль (`— ◡ ◡`, period 3, offset 0)
    Dactyl,
    /// Амфибрахий (`◡ — ◡`, period 3, offset 1)
    Amphibrach,
    /// Анапест (`◡ ◡ —`, period 3, offset 2)
    Anapest,
    /// Дольник (variable 1-2 unstressed intervals between ictuses)
    Dolnik,
    /// Non-metrical / prose rhythm
    Prose,
}

/// Bryzgunova Russian Intonation Constructions (ИК) detected directly from syllable prosody.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntonationContour {
    /// ИК-1: Declarative assertion — falling pitch across the intonational centre.
    Ik1Declarative,
    /// ИК-2: Wh-question or emphatic demand — high loudness + sharp fall on focus word.
    Ik2WhOrEmphasis,
    /// ИК-3: Yes/No polar question — steep pitch rise (`>= +3.5 st`) on stressed nucleus!
    Ik3PolarQuestion,
}

#[derive(Clone, PartialEq, Debug)]
pub struct LatticeSyllable {
    pub start_frame: u16,
    pub end_frame: u16,
    pub duration_ms: f32,
    pub energy_db: f32,
    pub pitch_st: Option<f32>,
    pub pitch_slope_st: f32,
    pub vowel_fullness: f32,
    pub prominence: f32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct MetreProfile {
    pub syllables: Vec<LatticeSyllable>,
    pub best_foot: PoeticFoot,
    /// Metrical alignment score in `[0.0, 1.0]`.
    pub foot_regularity: f32,
    pub intonation: IntonationContour,
}

fn classify_intonation(syllables: &[LatticeSyllable]) -> IntonationContour {
    if syllables.is_empty() {
        return IntonationContour::Ik1Declarative;
    }
    // Find the intonational centre (nucleus with strong prominence and largest pitch movement).
    let mut max_rise = f32::NEG_INFINITY;
    let mut focal_energy = -60.0f32;
    let mut focal_slope = 0.0f32;
    for s in syllables {
        if s.prominence >= 0.45 && s.pitch_slope_st > max_rise {
            max_rise = s.pitch_slope_st;
        }
        if s.prominence >= 0.65 && s.energy_db > focal_energy {
            focal_energy = s.energy_db;
            focal_slope = s.pitch_slope_st;
        }
    }
    if max_rise >= 3.2 {
        IntonationContour::Ik3PolarQuestion
    } else if focal_slope <= -3.8 && focal_energy > -15.5 {
        IntonationContour::Ik2WhOrEmphasis
    } else {
        IntonationContour::Ik1Declarative
    }
}

fn score_russian_metre(syllables: &[LatticeSyllable]) -> (PoeticFoot, f32) {
    if syllables.len() < 4 {
        return (PoeticFoot::Prose, 0.0);
    }
    let candidates = [
        (PoeticFoot::Trochee, 2usize, 0usize),
        (PoeticFoot::Iamb, 2, 1),
        (PoeticFoot::Dactyl, 3, 0),
        (PoeticFoot::Amphibrach, 3, 1),
        (PoeticFoot::Anapest, 3, 2),
    ];
    let mut best_foot = PoeticFoot::Prose;
    let mut best_score = 0.0f32;

    // Note Russian pyrrhic license (пиррихий): an ictus slot in Russian iamb/trochee may be
    // unstressed, whereas a non-ictus slot carrying strong lexical stress (`prominence > 0.68`)
    // is a hard metrical violation!
    for &(foot, period, offset) in &candidates {
        let mut ictus_sum = 0.0f32;
        let mut ictus_n = 0.0f32;
        let mut weak_pen = 0.0f32;
        let mut weak_n = 0.0f32;
        for (i, s) in syllables.iter().enumerate() {
            if i % period == offset {
                ictus_sum += s.prominence;
                ictus_n += 1.0;
            } else {
                weak_pen += s.prominence;
                if s.prominence > 0.72 {
                    weak_pen += 0.55;
                }
                weak_n += 1.0;
            }
        }
        let ictus_mean = if ictus_n > 0.0 { ictus_sum / ictus_n } else { 0.0 };
        let weak_mean = if weak_n > 0.0 { weak_pen / weak_n } else { 1.0 };
        let contrast = (ictus_mean - weak_mean + 0.35).clamp(0.0, 1.0);
        if contrast > best_score {
            best_score = contrast;
            best_foot = foot;
        }
    }

    // Check accentual Dolnik (intervals between stressed peaks in {1, 2} unstressed syllables).
    let peaks: Vec<usize> = syllables
        .iter()
        .enumerate()
        .filter(|(_, s)| s.prominence >= 0.58)
        .map(|(i, _)| i)
        .collect();
    if best_score < 0.58 && peaks.len() >= 3 {
        let intervals_ok = peaks
            .windows(2)
            .filter(|w| {
                let gap = w[1] - w[0] - 1;
                gap == 1 || gap == 2
            })
            .count();
        let dolnik_score = (intervals_ok as f32) / ((peaks.len() - 1) as f32) * 0.75;
        if dolnik_score > best_score && dolnik_score >= 0.52 {
            return (PoeticFoot::Dolnik, dolnik_score);
        }
    }

    if best_score < 0.48 {
        (PoeticFoot::Prose, best_score)
    } else {
        (best_foot, best_score)
    }
}

/// Context-sensitive phonetic sound-change rule (`source -> target / left _ right` with probability `prob`),
/// enabling valley/dialectal drift (`crawl/15` #01 & #05) directly on `PhonemeLattice`s.
#[derive(Clone, PartialEq, Debug)]
pub struct SoundChangeRule {
    pub source: Phone,
    pub target: Phone,
    pub left: Option<PhoneClass>,
    pub right: Option<PhoneClass>,
    /// Probability in `(0.0, 1.0]` that the sound shift applies in matching context.
    pub prob: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PhoneClass {
    AnyVowel,
    UnstressedReducedVowel,
    VoicedObstruent,
    VoicelessObstruent,
    PalatalizedConsonant,
    WordBoundary,
    Exact(Phone),
}

impl PhoneClass {
    pub fn matches(self, p: Option<Phone>) -> bool {
        match (self, p) {
            (PhoneClass::WordBoundary, None) => true,
            (PhoneClass::WordBoundary, Some(q)) => q.is_boundary(),
            (_, None) => false,
            (PhoneClass::AnyVowel, Some(q)) => q.is_vowel(),
            (PhoneClass::UnstressedReducedVowel, Some(q)) => {
                matches!(q, Phone::TurnA | Phone::Schwa | Phone::NearI)
            }
            (PhoneClass::VoicedObstruent, Some(q)) => q.is_obstruent() && q.is_voiced(),
            (PhoneClass::VoicelessObstruent, Some(q)) => q.is_obstruent() && !q.is_voiced(),
            (PhoneClass::PalatalizedConsonant, Some(q)) => !q.is_vowel() && q.is_palatalized(),
            (PhoneClass::Exact(want), Some(q)) => want == q,
        }
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct SoundChangeTransducer {
    pub name: String,
    pub rules: Vec<SoundChangeRule>,
}

impl SoundChangeTransducer {
    /// Southern Russian / Upper-Don shift (`г -> ɣ`, unstressed `ɐ -> a` strong akanye/yakanye).
    pub fn southern_russian_valley() -> Self {
        Self {
            name: "southern-valley".to_string(),
            rules: vec![
                SoundChangeRule {
                    source: Phone::G,
                    target: Phone::Gamma,
                    left: None,
                    right: None,
                    prob: 0.92,
                },
                SoundChangeRule {
                    source: Phone::NearI,
                    target: Phone::A,
                    left: Some(PhoneClass::PalatalizedConsonant),
                    right: None,
                    prob: 0.80,
                },
            ],
        }
    }

    /// Northern Russian Pomor / Vologda *оканье* + hard `ц/ч` cokan'je shift (`tɕ -> ts`).
    pub fn northern_tsokanje_valley() -> Self {
        Self {
            name: "northern-tsokanje".to_string(),
            rules: vec![
                SoundChangeRule {
                    source: Phone::Ch,
                    target: Phone::Ts,
                    left: None,
                    right: None,
                    prob: 0.85,
                },
                SoundChangeRule {
                    source: Phone::TurnA,
                    target: Phone::OpenO,
                    left: None,
                    right: None,
                    prob: 0.75,
                },
            ],
        }
    }

    /// Applies sound changes across the lattice, checking dominant preceding/succeeding context
    /// at each node and branching arcs probabilistically when `prob < 1.0`.
    pub fn apply(&self, lattice: &PhonemeLattice) -> PhonemeLattice {
        let n = lattice.nodes.len();
        let mut dom_in: Vec<Option<Phone>> = vec![None; n];
        let mut dom_out: Vec<Option<Phone>> = vec![None; n];
        let mut best_in = vec![f32::NEG_INFINITY; n];
        let mut best_out = vec![f32::NEG_INFINITY; n];
        for a in &lattice.arcs {
            let u = a.src.0 as usize;
            let v = a.dst.0 as usize;
            if a.log_prob > best_out[u] {
                best_out[u] = a.log_prob;
                dom_out[u] = Some(a.phone);
            }
            if a.log_prob > best_in[v] {
                best_in[v] = a.log_prob;
                dom_in[v] = Some(a.phone);
            }
        }

        let mut new_arcs = Vec::with_capacity(lattice.arcs.len() * 2);
        for a in &lattice.arcs {
            let left_p = dom_in[a.src.0 as usize];
            let right_p = dom_out[a.dst.0 as usize];
            let matched = self.rules.iter().find(|r| {
                r.source == a.phone
                    && r.left.map_or(true, |c| c.matches(left_p))
                    && r.right.map_or(true, |c| c.matches(right_p))
            });
            if let Some(rule) = matched {
                let p = rule.prob.clamp(0.01, 1.0);
                new_arcs.push(LatticeArc {
                    phone: rule.target,
                    log_prob: a.log_prob + p.ln(),
                    ..a.clone()
                });
                if p < 0.995 {
                    new_arcs.push(LatticeArc {
                        log_prob: a.log_prob + (1.0 - p).ln(),
                        ..a.clone()
                    });
                }
            } else {
                new_arcs.push(a.clone());
            }
        }

        let mut out = PhonemeLattice {
            nodes: lattice.nodes.clone(),
            arcs: new_arcs,
            total_frames: lattice.total_frames,
            snr_db: lattice.snr_db,
        };
        out.normalize_locally();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctc_lattice_retains_competing_vowel_reduction_and_palatalization() {
        let vocab = [Phone::Z, Phone::A, Phone::TurnA, Phone::M, Phone::O, Phone::K];
        let stride = vocab.len() + 1;
        // 5 spans x 2 frames = 10 frames: [z] [a/ɐ] [m] [o/ɐ] [k] ("замок" ambiguous stress!)
        let mut lp = vec![-8.0f32; 10 * stride];
        for f in 0..2 {
            lp[f * stride + 1] = -0.05; // z
        }
        for f in 2..4 {
            lp[f * stride + 2] = -0.45; // a
            lp[f * stride + 3] = -0.60; // ɐ (within beam!)
        }
        for f in 4..6 {
            lp[f * stride + 4] = -0.05; // m
        }
        for f in 6..8 {
            lp[f * stride + 5] = -0.40; // o
            lp[f * stride + 3] = -0.55; // ɐ (within beam!)
        }
        for f in 8..10 {
            lp[f * stride + 6] = -0.05; // k
        }

        let lat = PhonemeLattice::from_ctc_posteriors(&lp, 10, &vocab, None, 2.0, 24.0);
        lat.validate().expect("valid lattice");

        // Both замо́к [z ɐ m o k] and за́мок [z a m ɐ k] carry substantial posterior probability!
        let zamok_lock = lat.sequence_log_prob(&[Phone::Z, Phone::TurnA, Phone::M, Phone::O, Phone::K]);
        let zamok_castle = lat.sequence_log_prob(&[Phone::Z, Phone::A, Phone::M, Phone::TurnA, Phone::K]);
        assert!(zamok_lock > -3.0, "lock reading survived: {zamok_lock}");
        assert!(zamok_castle > -3.0, "castle reading survived: {zamok_castle}");
    }

    #[test]
    fn muffled_channel_disperses_high_freq_palatalization_without_breaking_normalization() {
        let mut lat = PhonemeLattice {
            nodes: vec![
                LatticeNode { frame_20ms: 0 },
                LatticeNode { frame_20ms: 4 },
                LatticeNode { frame_20ms: 9 },
                LatticeNode { frame_20ms: 13 },
            ],
            arcs: vec![
                LatticeArc {
                    src: NodeId(0),
                    dst: NodeId(1),
                    phone: Phone::M,
                    log_prob: 0.0,
                    prosody: ArcProsody::neutral_consonant(80, true),
                },
                LatticeArc {
                    src: NodeId(1),
                    dst: NodeId(2),
                    phone: Phone::A,
                    log_prob: 0.0,
                    prosody: ArcProsody::neutral_vowel(100),
                },
                LatticeArc {
                    src: NodeId(2),
                    dst: NodeId(3),
                    phone: Phone::Tj, // мать [matʲ] vs мат [mat]
                    log_prob: 0.0,
                    prosody: ArcProsody::neutral_consonant(80, false),
                },
            ],
            total_frames: 13,
            snr_db: 22.0,
        };
        lat.normalize_locally();

        let muffled = lat.transmit_channel(15.0, true, None);
        muffled.validate().expect("muffled lattice valid");
        let hard_alt = muffled.sequence_log_prob(&[Phone::M, Phone::A, Phone::T]);
        assert!(
            hard_alt > -4.0,
            "muffled shutter introduces [t] competitor alongside [tʲ]: {hard_alt}"
        );
    }
}
