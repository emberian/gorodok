use gorodok::epistemic::AuditGrade;
use gorodok::town::run_berezovka_incident;

fn main() {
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
