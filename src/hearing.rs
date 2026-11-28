//! What a hearing can be cited for.
//!
//! The mass of a reading is the parser's unconditional posterior, already
//! scaled by the lattice's retained mass. Two conditions decide whether a
//! claim can be cited from a hearing, and neither is a chosen number.
//!
//! Noise: the mass must be strictly above the largest pooled mass the same
//! decoder and parser give to any reading of non-speech in the same channel.
//! At or below that the room alone could have produced it. The measured floors
//! are in `fixtures/hearing/noise_floor.tsv`, written by `tests/hearing_floor.rs`.
//!
//! Uniqueness: the mass must be strictly above one half. Readings of one
//! hearing are mutually exclusive, so this is the smallest cut at which a
//! hearing never backs two claims that no single reading supports together;
//! below it «за́мок» and «замо́к» could both be cited from the same breath.
//!
//! The speaker's gate answers for every reading that can contribute to a
//! citable claim, and every listener uses the same cut.
use crate::phoneme::{BandAttenuation, IntonationContour, PhonemeLattice};
use crate::russian::{
    synthesize_russian_lattice, DialectProfile, LatticeParseHypothesis, ParseDistribution,
    ParsedSpeechAct, RussianLexicon,
};
use std::sync::OnceLock;

pub const NOISE_FLOOR_TABLE: &str = include_str!("../fixtures/hearing/noise_floor.tsv");

/// Largest pooled reading mass over a sample of non-speech draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseFloor {
    pub draws: u32,
    /// Draws in which any reading at all received mass.
    pub nonzero: u32,
    pub max: f32,
    pub mean: f32,
}

impl NoiseFloor {
    pub fn row(&self, channel: &str) -> String {
        format!(
            "{channel}\t{}\t{}\t{:.6}\t{:.6}",
            self.draws, self.nonzero, self.max, self.mean
        )
    }
}

/// The two channels speech arrives through: sampled phone confusion on a
/// symbolic lattice, and a waveform decoded by the recogniser.
pub const LATTICE_CHANNEL: &str = "lattice";
pub const WAVEFORM_CHANNEL: &str = "waveform";

pub fn recorded(channel: &str) -> NoiseFloor {
    static TABLE: OnceLock<Vec<(String, NoiseFloor)>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            NOISE_FLOOR_TABLE
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
                .map(|l| {
                    let f: Vec<&str> = l.split('\t').collect();
                    let number = |i: usize| f[i].parse::<f32>().expect("noise floor table");
                    (
                        f[0].to_string(),
                        NoiseFloor {
                            draws: number(1) as u32,
                            nonzero: number(2) as u32,
                            max: number(3),
                            mean: number(4),
                        },
                    )
                })
                .collect()
        })
        .iter()
        .find(|(name, _)| name == channel)
        .expect("channel in noise floor table")
        .1
}

#[cfg(test)]
thread_local! {
    pub(crate) static FLOOR_UNDER_TEST: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// The noise floor of the channel this lattice came through.
pub fn floor(lattice: &PhonemeLattice) -> f32 {
    #[cfg(test)]
    if let Some(f) = FLOOR_UNDER_TEST.with(|f| f.get()) {
        return f;
    }
    recorded(if lattice.aligned_paths {
        WAVEFORM_CHANNEL
    } else {
        LATTICE_CHANNEL
    })
    .max
}

pub const MAJORITY: f32 = 0.5;

pub fn cut(lattice: &PhonemeLattice) -> f32 {
    floor(lattice).max(MAJORITY)
}

pub fn citable(mass: f32, lattice: &PhonemeLattice) -> bool {
    mass > cut(lattice)
}

/// An upper bound on the mass of any single claim this reading supports: all
/// assertions that could entail a common claim with it. Exact for positive
/// assertions. Other acts stand alone.
pub fn pooled_mass(h: &LatticeParseHypothesis, readings: &[LatticeParseHypothesis]) -> f32 {
    let ParsedSpeechAct::Assert { proposition: p, .. } = &h.act else {
        return h.posterior;
    };
    readings
        .iter()
        .filter(|r| {
            matches!(&r.act, ParsedSpeechAct::Assert { proposition: q, .. }
                if crate::weakening::may_share_a_consequence(&p.slots(), &q.slots()))
        })
        .map(|r| r.posterior)
        .sum()
}

pub fn largest_pooled_mass(dist: &ParseDistribution) -> f32 {
    dist.hypotheses
        .iter()
        .map(|h| pooled_mass(h, &dist.hypotheses))
        .fold(0., f32::max)
}

/// To act on one reading as what was said (answer it, follow it up), it must be
/// more probable than everything else together, the unresolved part included.
pub fn understood(h: &LatticeParseHypothesis) -> bool {
    h.posterior > MAJORITY
}

pub fn measure(lexicon: &RussianLexicon, draws: impl Iterator<Item = PhonemeLattice>) -> NoiseFloor {
    let (mut n, mut nonzero, mut max, mut sum) = (0, 0, 0f32, 0f64);
    for lattice in draws {
        let m = largest_pooled_mass(&lexicon.parse_distribution(&lattice, usize::MAX));
        n += 1;
        nonzero += (m > 0.) as u32;
        max = max.max(m);
        sum += m as f64;
    }
    NoiseFloor {
        draws: n,
        nonzero,
        max,
        mean: (sum / n.max(1) as f64) as f32,
    }
}

pub const LATTICE_NOISE_SEEDS: u64 = 256;

/// Non-speech through the sampled lattice channel: a stretch with no phones in
/// it, at each source level and through each barrier the town has, for seeds
/// `0..LATTICE_NOISE_SEEDS`.
pub fn lattice_channel_noise() -> impl Iterator<Item = PhonemeLattice> {
    let bands = [
        BandAttenuation::OPEN_QUIET_ROOM,
        BandAttenuation::open_distance(8., 46.),
        BandAttenuation::latched_shutter(16.),
        BandAttenuation::closed_timber_door(34.),
        BandAttenuation::thick_wall(34.),
    ];
    [26f32, 10., 0.].into_iter().flat_map(move |snr| {
        let quiet = synthesize_russian_lattice(
            "",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik1Declarative,
            snr,
        );
        bands.into_iter().flat_map(move |band| {
            let quiet = quiet.clone();
            (0..LATTICE_NOISE_SEEDS).map(move |seed| quiet.transmit_sampled(band, seed, None))
        })
    })
}
