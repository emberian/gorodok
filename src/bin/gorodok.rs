use gorodok::epistemic::AuditGrade;
use gorodok::town::run_berezovka_incident;

use gorodok::audio::{realize_utterance, AudioResult, Barrier, Models, RoomChannel, Wave};
use gorodok::epistemic::{
    reply_to, EpistemicAuditor, ProposedUtterance, SpeechActIntent, UtteranceMode,
};
use gorodok::percept::{PerceptObservation, RelativeDirection};
use gorodok::phoneme::{IntonationContour, PhonemeLattice};
use gorodok::russian::ParseDistribution;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const HELP:&str="gorodok inspect-berezovka\ngorodok speak --models-dir DIR --to NAME --wav FILE [--out-wav FILE]\ngorodok synth-question --models-dir DIR --text TEXT --out FILE";

fn main() {
    if let Err(e) = run() {
        eprintln!("gorodok: {e}");
        std::process::exit(1);
    }
}

fn run() -> AudioResult<()> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "inspect-berezovka".into());
    let allowed: &[&str] = match command.as_str() {
        "inspect-berezovka" if args.len() == 0 => {
            inspect();
            return Ok(());
        }
        "--help" | "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        "speak" => &["--models-dir", "--to", "--wav", "--out-wav"],
        "synth-question" => &["--models-dir", "--text", "--out"],
        _ => return Err(HELP.into()),
    };
    let mut flags = BTreeMap::new();
    while let Some(flag) = args.next() {
        if !allowed.contains(&flag.as_str()) {
            return Err(format!("unknown option {flag}\n{HELP}").into());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        if flags.insert(flag, value).is_some() {
            return Err("duplicate option".into());
        }
    }
    let get = |key: &str| {
        flags
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("missing {key}"))
    };
    let dir = flags
        .get("--models-dir")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("GORODOK_MODELS_DIR").map(PathBuf::from))
        .ok_or("missing --models-dir or GORODOK_MODELS_DIR")?;
    let mut models = Models::open(&dir)?;
    if command == "synth-question" {
        let text = get("--text")?;
        let wh = text
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches(|c: char| !c.is_alphabetic() && c != '\u{301}')
            .replace(['\u{301}', '+'], "")
            .to_lowercase();
        let contour = if !text.trim_end().ends_with('?') {
            IntonationContour::Ik1Declarative
        } else if [
            "кто",
            "где",
            "когда",
            "как",
            "чем",
            "откуда",
            "что",
            "почему",
        ]
        .contains(&wh.as_str())
        {
            IntonationContour::Ik2WhOrEmphasis
        } else {
            IntonationContour::Ik3PolarQuestion
        };
        let path = Path::new(get("--out")?);
        let wave = models.perform(text, "xenia", contour)?;
        wave.write(path)?;
        println!(
            "{} Hz mono, {} samples → {}",
            wave.rate,
            wave.samples.len(),
            path.display()
        );
        return Ok(());
    }

    let wave = Wave::read(Path::new(get("--wav")?))?;
    let name = get("--to")?;
    let mut world = run_berezovka_incident().world;
    let profile = world
        .residents
        .values()
        .find(|r| r.name.to_lowercase() == name.to_lowercase() || r.id.0.to_string() == name)
        .cloned()
        .ok_or_else(|| format!("unknown resident {name}; use the Russian name or numeric ID"))?;
    let (incoming, median_hz) = models.listen(&wave, RelativeDirection::SameRoom)?;
    let seq = world
        .hear_visitor(profile.id, incoming.lattice, incoming.voice)
        .map_err(|e| format!("{e:?}"))?;
    let log = world.visible_percepts(profile.id);
    let PerceptObservation::Speech { lattice, .. } = &log[seq.0 as usize].observation else {
        unreachable!()
    };
    println!(
        "{} heard percept #{} · median F0 {:?} Hz",
        profile.name, seq.0, median_hz
    );
    let heard = world.lexicon.parse_distribution(lattice, usize::MAX);
    trace(lattice, &heard);
    let memory = world.build_private_memory(profile.id);
    let proposal = reply_to(log, &memory, &world.lexicon, profile.dialect, &heard);
    let dry = RoomChannel {
        metres: 1.,
        barrier: Barrier::Open,
        noise_dbfs: f32::NEG_INFINITY,
        seed: 0,
    };
    let fallback = ProposedUtterance {
        act: SpeechActIntent::Evade,
        contour: IntonationContour::Ik1Declarative,
        mode: UtteranceMode::NonAssertoric,
    };
    let mut candidates = vec![proposal];
    if candidates[0] != fallback {
        candidates.push(fallback);
    }
    for candidate in candidates {
        println!(
            "Reply intent {:?}\nWarrant {:?}",
            candidate.act, candidate.mode
        );
        let (reply, rx) = realize_utterance(
            &mut models,
            log,
            &world.lexicon,
            &candidate,
            profile.silero_voice,
            dry,
        )?;
        match EpistemicAuditor::verify_realization(
            log,
            &memory,
            &world.lexicon,
            profile.dialect,
            &candidate,
            rx,
        ) {
            Ok(auth) => {
                println!(
                    "Reply «{}» · {} · {:?}",
                    world.lexicon.wording(&candidate.act).unwrap_or_default(),
                    profile.silero_voice,
                    auth.grade
                );
                trace(
                    &auth.lattice,
                    &world.lexicon.parse_distribution(&auth.lattice, usize::MAX),
                );
                if let Some(path) = flags.get("--out-wav") {
                    reply.write(Path::new(path))?;
                    println!("Reply WAV {path}");
                }
                return Ok(());
            }
            Err(refusal) => println!("Withheld performance · {refusal:?}"),
        }
    }
    Err("no authorized reply performance".into())
}

fn trace(l: &PhonemeLattice, d: &ParseDistribution) {
    println!(
        "/{}/ · {} frames at 50 Hz · {} nodes, {} arcs · retained {:.6} · unresolved {:.6}",
        l.debug_best_ipa().trim(),
        l.total_frames,
        l.nodes.len(),
        l.arcs.len(),
        l.retained_mass,
        d.unresolved_mass
    );
    let m = l.scan_metre();
    println!("{:?} · {:?}", m.intonation, m.best_foot);
    for s in m.syllables {
        println!(
            "  vowel [{}..{}] {:.0} ms, {:.1} dBFS, F0 {:?} st, Δ {:+.2} st",
            s.start_frame, s.end_frame, s.duration_ms, s.energy_db, s.pitch_st, s.pitch_slope_st
        );
    }
    for h in &d.hypotheses {
        println!(
            "  {:.6} «{}» {:?}",
            h.posterior,
            h.surface_words.join(" "),
            h.act
        );
    }
}

fn inspect() {
    let rep = run_berezovka_incident();
    let c = &rep.conservation;

    println!("========================================================================================");
    println!("  ПОЧТОВАЯ СТАНЦИЯ «БЕРЁЗОВКА» — CAUSAL, PHONETIC & EPISTEMIC KERNEL INSPECTION");
    println!("========================================================================================\n");

    // 1. Causal DAG & Conservation Summary
    println!("1. WORLD CAUSAL DAG & CONSERVATION INVARIANTS");
    println!("----------------------------------------------------------------------------------------");
    println!(
        "  Residents              : {}  |  Committed CausalEvents : {}  |  Sealed Percepts : {}",
        rep.world.residents.len(),
        c.total_events,
        c.total_percepts
    );
    println!(
        "  12-Verb Basis Covered  : {}/12  |  Undeclared-Read Faults : {}",
        c.distinct_verb_kinds_committed, c.undeclared_read_violations
    );
    println!(
        "  Conserved Silver       : {} -> {} kopeks",
        c.initial_silver_kopeks, c.final_silver_kopeks
    );
    println!(
        "  Conserved Sealing Wax  : {} -> {} units (stock={}, intact_seals={}, remnants={})",
        c.initial_wax_units,
        c.final_wax_units,
        c.wax_in_stock,
        c.wax_in_intact_seals,
        c.wax_in_remnants
    );
    println!(
        "  Obligation #1 (Никита) : {:?} (due Bell 1)  |  Obligation #2 (Марфа) : {:?} (due Bell 2)",
        c.nikita_obligation_status, c.marfa_obligation_status
    );
    println!(
        "  Bare-Eye vs Loupe Seal : {}: {:?} (nick={:?})  vs  {}: {:?} (nick={:?})\n",
        rep.loupe_contrast.bare_eye_observer,
        rep.loupe_contrast.bare_eye_seal,
        rep.loupe_contrast.bare_eye_cord_nicked,
        rep.loupe_contrast.loupe_observer,
        rep.loupe_contrast.loupe_seal,
        rep.loupe_contrast.loupe_cord_nicked,
    );

    // 2. Phoneme Lattices, Prosodic Contours, & Two-Valley Poetic Drift
    println!("2. 50 HZ IPA PHONEME LATTICES, ИК-1/ИК-3 PROSODY & DIALECTAL VERSE DRIFT");
    println!("----------------------------------------------------------------------------------------");
    println!(
        "  {:<34} {:<16} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6}  {}",
        "Channel / Dialect Trace", "Spk->Lst", "Nodes", "Arcs", "Bytes", "SNR", "RetM", "Unres", "1-Best IPA"
    );
    for s in &rep.phonetic_samples {
        let pair = format!("{}->{}", s.speaker, s.listener);
        println!(
            "  {:<34} {:<16} {:>5} {:>5} {:>6} {:>5.1} {:>6.2} {:>6.2}  /{}/",
            s.label,
            pair,
            s.node_count,
            s.arc_count,
            s.approx_bytes,
            s.snr_db,
            s.retained_mass,
            s.unresolved_mass,
            s.best_ipa
        );
    }
    println!(
        "\n  Shutter Voice Cue ({}) : SNR={:.1} dB, co_visible={}, P(Фёдор)={:.3}, P(Никита)={:.3}",
        rep.shutter_ambiguity.listener,
        rep.shutter_ambiguity.snr_db,
        rep.shutter_ambiguity.co_visible,
        rep.shutter_ambiguity.prob_fyodor,
        rep.shutter_ambiguity.prob_nikita
    );
    println!(
        "  Prosodic Minimal Pair  : «{}»",
        rep.ik_contrast.surface_words
    );
    println!(
        "    - {:?} -> {:?}",
        rep.ik_contrast.ik1_contour, rep.ik_contrast.ik1_parsed_act
    );
    println!(
        "    - {:?} -> {:?}",
        rep.ik_contrast.ik3_contour, rep.ik_contrast.ik3_parsed_act
    );
    let vd = &rep.verse_drift;
    println!("  Oral Verse Drift       : «{}»", vd.inscription);
    println!(
        "    - Тихон (Northern)   : /{}/ -> {:?} (reg={:.2}, clausula={})",
        vd.tikhon_northern_ipa, vd.tikhon_foot, vd.tikhon_regularity, vd.tikhon_clausula
    );
    println!(
        "    - Кузьма (ear shift) : /{}/ -> {:?} (clausula={})",
        vd.kuzma_transduced_ipa, vd.kuzma_transduced_foot, vd.kuzma_transduced_clausula
    );
    println!(
        "    - Кузьма (Southern)  : /{}/ -> {:?} (reg={:.2}, clausula={}, rhyme={:.2})\n",
        vd.kuzma_southern_ipa,
        vd.kuzma_southern_foot,
        vd.kuzma_southern_regularity,
        vd.kuzma_southern_clausula,
        vd.cross_valley_rhyme_score
    );

    // 3. Epistemic Non-Escalation & Aspectual Gate Verdicts
    println!("3. EPISTEMIC NON-ESCALATION, ASPECTUAL GATES & LOGGED LIES");
    println!("----------------------------------------------------------------------------------------");
    println!("  Admitted Spoken Claims & Commitments:");
    for a in &rep.admitted_speech {
        let badge = match &a.grade {
            AuditGrade::Sufficient => "Sufficient".to_string(),
            AuditGrade::ThinIdentification => "ThinIdentification (dusk silhouette)".to_string(),
            AuditGrade::LoggedLie(rec) => {
                format!("LoggedLie(edit={:?}, motive={:?})", rec.edit, rec.motive)
            }
        };
        println!(
            "    [ev#{:02}] {:<8} «{:<36}» -> {}",
            a.event_seq, a.speaker, a.utterance, badge
        );
    }
    println!("\n  Kernel Epistemic & Aspectual Refusals:");
    for r in &rep.refusal_checks {
        println!(
            "    [REFUSED] {:<8} «{:<34}» ({}) -> {:?}",
            r.resident, r.attempted_utterance, r.check_name, r.refusal
        );
    }
    println!();

    // 4. Counterfactual Witness Erasure & Indistinguishability
    println!("4. COUNTERFACTUAL WITNESS ERASURE & PERCEPTUAL INDISTINGUISHABILITY");
    println!("----------------------------------------------------------------------------------------");
    let cf = &rep.counterfactual;
    println!(
        "  Omitted Event #{} ({}): {} -> {} committed events (silver={} kopeks, wax={} units)",
        cf.omitted_event_seq,
        cf.omitted_description,
        cf.original_events,
        cf.counterfactual_events,
        cf.counterfactual_silver_kopeks,
        cf.counterfactual_wax_units
    );
    for (idx, desc, err) in &cf.skipped_actions {
        println!("    - Dropped schedule #{:02} [{}] -> {:?}", idx, desc, err);
    }
    println!(
        "  Post-Erasure Rumor Admissibility: Марфа={} | Кузьма(мол)={} | Лука(говорят)={} | Софья discovery survived={}",
        cf.marfa_rumor_admissible_in_cf,
        cf.kuzma_mol_admissible_in_cf,
        cf.luka_govoryat_admissible_in_cf,
        cf.sofya_tamper_discovery_survived
    );
    let ind = &rep.indistinguishability;
    println!(
        "  Indistinguishability ({}) : dusk_silhouette={} (face_clarity={:.2}) | closed_door_rattle={}",
        ind.observer,
        ind.dusk_silhouette_indistinguishable,
        ind.dusk_silhouette_face_clarity,
        ind.closed_door_rattle_indistinguishable
    );
}
