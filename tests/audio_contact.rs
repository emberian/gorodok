use gorodok::audio::*;
use gorodok::phoneme::IntonationContour;
use gorodok::russian::RussianLexicon;
use std::path::{Path, PathBuf};

fn fixture(name: &str, ext: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/audio")
        .join(format!("{name}.{ext}"))
}
fn floats(path: &Path) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes.len() % 4, 0);
    bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
        .collect()
}
const TAKES: &[(&str, &str)] = &[
    ("castle", "Э́то за́мок."),
    ("lock", "Э́то замо́к."),
    ("nursed", "Лука́ вы́ходил."),
    ("left", "Лука́ выходи́л."),
    ("statement", "Фёдор откры́л сунду́к."),
    ("question", "Фёдор откры́л сунду́к?"),
    ("learner", "Кто́ открывал сунду́к?"),
    ("shutter", "Фёдор откры́л сунду́к."),
];

#[test]
fn kaldi_fbank_matches_independent_dft() {
    let actual = features(&floats(&fixture("fbank-input", "f32"))).mel;
    let reference = floats(&fixture("fbank-reference", "f32"));
    assert_eq!(actual.len(), reference.len());
    let max = actual
        .iter()
        .zip(reference)
        .map(|(a, b)| (a - b).abs())
        .fold(0., f32::max);
    println!(
        "{} log-mel values, maximum absolute difference {max:e}",
        actual.len()
    );
    assert!(max <= 1e-5, "maximum log-mel difference {max}");
}

#[test]
fn recorded_zipa_and_prosody() -> AudioResult<()> {
    let tokens = read_tokens(&std::fs::read_to_string(fixture("tokens", "txt"))?)?;
    let mut takes = std::collections::BTreeMap::new();
    for &(name, _) in TAKES {
        let wave = Wave::read(&fixture(name, "wav"))?;
        let f = features(&wave.mono_16k()?);
        let post = floats(&fixture(name, "f32"));
        let l = decode(&post, &tokens, &f)?;
        assert_eq!(l.total_frames as usize, (f.mel.len() / 80 - 7) / 2);
        l.validate().unwrap();
        assert!(l.forward_scores().last().unwrap().abs() < 1e-4);
        let m = l.scan_metre();
        let nuclei: Vec<_> = m
            .syllables
            .iter()
            .map(|s| (s.duration_ms, s.energy_db, s.pitch_slope_st))
            .collect();
        println!(
            "{name:10} {:3} frames {:4} arcs {:.6} /{}/ {:?} {:?}",
            l.total_frames,
            l.arcs.len(),
            l.retained_mass,
            l.debug_best_ipa().trim(),
            m.intonation,
            nuclei
        );
        assert!(l.retained_mass > 0. && l.retained_mass <= 1.);
        takes.insert(name, l);
    }
    let best = |name: &str| takes[name].debug_best_ipa();
    assert_ne!(best("castle"), best("lock"));
    let vowel = |name: &str, i| takes[name].scan_metre().syllables[i as usize].clone();
    assert!(vowel("castle", 2).duration_ms > vowel("castle", 3).duration_ms);
    assert!(vowel("lock", 2).duration_ms < vowel("lock", 3).duration_ms);
    assert_ne!(
        takes["nursed"].scan_metre().syllables,
        takes["left"].scan_metre().syllables
    );
    assert_eq!(
        takes["statement"].scan_metre().intonation,
        IntonationContour::Ik1Declarative
    );
    assert_eq!(
        takes["question"].scan_metre().intonation,
        IntonationContour::Ik3PolarQuestion
    );
    assert_ne!(best("statement"), best("shutter"));
    assert!(takes["shutter"].retained_mass < takes["statement"].retained_mass);
    let dist = RussianLexicon::town_default().parse_distribution(&takes["learner"], usize::MAX);
    assert!(dist.unresolved_mass >= 1. - takes["learner"].retained_mass - 1e-5);
    assert!(!dist.hypotheses.is_empty(), "{dist:?}");
    Ok(())
}

#[test]
#[ignore = "requires GORODOK_MODELS_DIR and CPU model worker"]
fn live_silero_and_zipa() -> AudioResult<()> {
    let dir = std::env::var("GORODOK_MODELS_DIR")?;
    let mut models = Models::open(Path::new(&dir))?;
    let strict = std::env::var_os("GORODOK_STRICT_AUDIO_REFERENCE").is_some();
    for &(name, text) in TAKES {
        let raw = if name == "question" {
            models.perform(text, "xenia", IntonationContour::Ik3PolarQuestion)?
        } else {
            models.synthesize(text, "xenia")?
        };
        let take = if name == "shutter" {
            RoomChannel {
                metres: 3.,
                barrier: Barrier::LatchedShutter,
                noise_dbfs: -43.,
                seed: 17,
            }
            .receive(&raw)
        } else {
            raw
        };
        let recorded = Wave::read(&fixture(name, "wav"))?;
        assert_eq!(take.rate, recorded.rate);
        assert_eq!(take.samples.len(), recorded.samples.len());
        let pcm_diff = take
            .samples
            .iter()
            .zip(&recorded.samples)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f32::max);
        let rms = (take
            .samples
            .iter()
            .zip(&recorded.samples)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            / take.samples.len() as f32)
            .sqrt();
        // The reference is PCM16; CPU convolution kernels can round differently.
        // Bound isolated peaks as well as energy over the entire take.
        assert!(
            pcm_diff <= (if strict { 1. } else { 4. }) / 32768. && rms <= 0.5 / 32768.,
            "{name}: peak {pcm_diff}, RMS {rms}"
        );
        let f = features(&recorded.mono_16k()?);
        let measured = models.posteriors(&f)?;
        let saved = floats(&fixture(name, "f32"));
        assert_eq!(measured.len(), saved.len());
        let max = measured
            .iter()
            .zip(&saved)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f32::max);
        let max_tv = measured
            .chunks_exact(models.tokens.len())
            .zip(saved.chunks_exact(models.tokens.len()))
            .map(|(a, b)| {
                a.iter()
                    .zip(b)
                    .map(|(a, b)| (a.exp() - b.exp()).abs())
                    .sum::<f32>()
                    / 2.
            })
            .fold(0., f32::max);
        assert!(
            max <= (if strict { 1e-5 } else { 2e-5 }) && max_tv <= 2e-6,
            "{name}: log posterior difference {max}, row total variation {max_tv}"
        );
        let live = decode(&measured, &models.tokens, &f)?;
        let reference = decode(&saved, &models.tokens, &f)?;
        assert_eq!(live.debug_best_ipa(), reference.debug_best_ipa());
        assert_eq!(live.scan_metre(), reference.scan_metre());
    }
    // The requested sample stresses the monosyllable кто and leaves the verb
    // unmarked. Move the verb's stress explicitly for an additional L2 take.
    let shifted = models.synthesize("Кто́ откры́вал сунду́к?", "xenia")?;
    let measured = models.hear(&shifted)?;
    let ordinary = Wave::read(&fixture("learner", "wav"))?;
    // Compare at the same PCM16 precision as the fixture.
    assert!(
        shifted.samples.len() != ordinary.samples.len()
            || shifted
                .samples
                .iter()
                .zip(&ordinary.samples)
                .any(|(a, b)| (a - b).abs() > 1. / 32768.),
        "moving the verb stress did not change the recording"
    );
    let dist = RussianLexicon::town_default().parse_distribution(&measured, usize::MAX);
    println!(
        "откры́вал: /{}/, retained {:.6}, unresolved {:.6}, strongest {:?}",
        measured.debug_best_ipa().trim(),
        measured.retained_mass,
        dist.unresolved_mass,
        dist.hypotheses.first().map(|h| (&h.act, h.posterior))
    );
    assert!(dist.unresolved_mass >= 1. - measured.retained_mass - 1e-5);
    use gorodok::epistemic::{ProposedUtterance, SpeechActIntent, UtteranceMode};
    use gorodok::percept::PerceptObservation;
    use gorodok::town::{build_berezovka_world, RES_DUNYA, RES_PYOTR};
    use gorodok::world::{PhysicalEmission, ScheduledInput, World, WorldVerb};
    let town = build_berezovka_world();
    let neighbours = [RES_PYOTR, RES_DUNYA]
        .map(|id| town.residents[&id].clone())
        .to_vec();
    let mut w = World::new(
        town.world_seed,
        town.current_day_part,
        town.official_seal_mark,
        town.ledger,
        neighbours,
    )
    .unwrap();
    let act = ScheduledInput::ResidentAction {
        tick_ms: 100,
        actor: RES_PYOTR,
        verb: WorldVerb::Evade {
            responding_to: None,
            proposal: ProposedUtterance {
                act: SpeechActIntent::Accept,
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::NonAssertoric,
            },
        },
    };
    w.commit_with_audio(act, Some(&mut models))
        .map_err(|e| format!("live world admission: {e:?}"))?;
    let PhysicalEmission::Spoken { received, .. } = &w.events.last().unwrap().emission else {
        panic!("missing performance")
    };
    for &id in &[RES_PYOTR, RES_DUNYA] {
        let PerceptObservation::Speech { lattice, voice, .. } =
            &w.visible_percepts(id).last().unwrap().observation
        else {
            panic!("missing speech percept")
        };
        assert_eq!(lattice, &received[&id].lattice);
        assert_eq!(voice, &received[&id].voice);
    }
    assert_ne!(received[&RES_PYOTR], received[&RES_DUNYA]);
    Ok(())
}
