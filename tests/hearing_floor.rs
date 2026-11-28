//! Measures the hearing floor of each channel and checks it against
//! `fixtures/hearing/noise_floor.tsv`. With `GORODOK_WRITE_FIXTURES=1` the
//! measured row replaces the recorded one instead.
use gorodok::audio::{AudioResult, Barrier, Models, RoomChannel, Wave};
use gorodok::hearing::{self, NoiseFloor, LATTICE_CHANNEL, WAVEFORM_CHANNEL};
use gorodok::russian::RussianLexicon;
use std::path::Path;

fn check(channel: &str, measured: NoiseFloor) {
    let row = measured.row(channel);
    println!("{row}");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/hearing/noise_floor.tsv");
    let table = std::fs::read_to_string(&path).unwrap();
    if std::env::var_os("GORODOK_WRITE_FIXTURES").is_some() {
        let updated: String = table
            .lines()
            .map(|l| {
                if l.split('\t').next() == Some(channel) {
                    row.clone() + "\n"
                } else {
                    l.to_string() + "\n"
                }
            })
            .collect();
        std::fs::write(&path, updated).unwrap();
    } else {
        assert!(
            table.lines().any(|l| l == row),
            "recorded noise floor for {channel} is not the measured one"
        );
        assert_eq!(hearing::recorded(channel), measured_as_recorded(&row));
    }
}

fn measured_as_recorded(row: &str) -> NoiseFloor {
    let f: Vec<&str> = row.split('\t').collect();
    NoiseFloor {
        draws: f[1].parse().unwrap(),
        nonzero: f[2].parse().unwrap(),
        max: f[3].parse().unwrap(),
        mean: f[4].parse().unwrap(),
    }
}

#[test]
fn lattice_channel_floor() {
    let lexicon = RussianLexicon::town_default();
    check(
        LATTICE_CHANNEL,
        hearing::measure(&lexicon, hearing::lattice_channel_noise()),
    );
}

pub const WAVEFORM_NOISE_SEEDS: u64 = 64;

/// Room noise with nobody speaking, as the recogniser receives it: 1 s and
/// 2.5 s takes at four noise levels spanning a quiet room to rain on the
/// shutter, seeds `0..WAVEFORM_NOISE_SEEDS`, quantised to PCM16 like speech.
#[test]
#[ignore = "requires GORODOK_MODELS_DIR and CPU model worker"]
fn waveform_channel_floor() -> AudioResult<()> {
    let dir = std::env::var("GORODOK_MODELS_DIR")?;
    let mut models = Models::open(Path::new(&dir))?;
    let lexicon = RussianLexicon::town_default();
    let mut draws = Vec::new();
    let mut undecodable = 0;
    for samples in [24_000usize, 60_000] {
        for noise_dbfs in [-58f32, -46., -34., -22.] {
            for seed in 0..WAVEFORM_NOISE_SEEDS {
                let mut take = RoomChannel {
                    metres: 1.,
                    barrier: Barrier::Open,
                    noise_dbfs,
                    seed,
                }
                .receive(&Wave {
                    rate: 24_000,
                    samples: vec![0.; samples],
                });
                for s in &mut take.samples {
                    *s = (*s * 32768.).round().clamp(-32768., 32767.) / 32768.;
                }
                match models.hear(&take) {
                    Ok(lattice) => draws.push(lattice),
                    Err(_) => undecodable += 1,
                }
            }
        }
    }
    println!(
        "{} noise takes decoded to a lattice, {undecodable} to nothing",
        draws.len()
    );
    let mut measured = hearing::measure(&lexicon, draws.into_iter());
    // A take the recogniser returns nothing for carries no reading.
    measured.mean = measured.mean * measured.draws as f32 / (measured.draws + undecodable) as f32;
    measured.draws += undecodable;
    check(WAVEFORM_CHANNEL, measured);
    Ok(())
}
