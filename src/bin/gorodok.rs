//! The clock, physiology and transcript reader live outside the residents.
use gorodok::epistemic::*;
use gorodok::ledger::{LedgerValue, ObligationStatus, ResidentId};
use gorodok::mind::ResidentMind;
use gorodok::percept::{DayPart, PerceptSeq};
use gorodok::russian::{EpistemicStance, EvidentialSource, ParsedSpeechAct};
use gorodok::town::*;
use gorodok::world::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use gorodok::audio::{realize_utterance, AudioResult, Barrier, Models, RoomChannel, Wave};
use gorodok::percept::{PerceptObservation, RelativeDirection};
use gorodok::phoneme::{IntonationContour, PhonemeLattice};
use gorodok::russian::ParseDistribution;
use std::path::{Path, PathBuf};

const HELP: &str = "gorodok inspect-berezovka\ngorodok erasure-diff [--transcript A|B]\ngorodok speak [--models-dir DIR] --to NAME --wav FILE [--out-wav FILE]\ngorodok synth-question [--models-dir DIR] --text TEXT --out FILE";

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
            let world = build_inhabited_berezovka(WORLD_SEED_BEREZOVKA);
            println!(
                "Берёзовка · {} residents · {} kopeks · {} wax units",
                world.residents.len(),
                world.ledger.current_silver_kopeks(),
                world.ledger.current_wax_units()
            );
            for p in world.residents.values() {
                let place = world
                    .ledger
                    .resident_place(p.id)
                    .and_then(|id| world.ledger.place(id))
                    .unwrap();
                println!(
                    "{}: {} · {} · {} · {} percepts",
                    p.id.0,
                    p.name,
                    p.role,
                    place.name,
                    world.visible_percepts(p.id).len()
                );
            }
            return Ok(());
        }
        "--help" | "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        "erasure-diff" => {
            match args.collect::<Vec<_>>().as_slice() {
                [] => print!("{}", report(&simulate(false), &simulate(true))),
                [flag, world] if flag == "--transcript" && (world == "A" || world == "B") => {
                    for ((step, _), line) in simulate(world == "B").lines {
                        println!(
                            "D{} {}  {}  «{}»  {}",
                            step / 48 + 1,
                            clock(step),
                            line.who,
                            line.words,
                            line.why
                        );
                    }
                }
                _ => return Err(HELP.into()),
            }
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
    let mut world = build_inhabited_berezovka(WORLD_SEED_BEREZOVKA);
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

#[derive(Clone)]
struct Line {
    who: &'static str,
    words: String,
    why: String,
    discovery: bool,
    act: Option<ParsedSpeechAct>,
    mode: UtteranceMode,
}
struct Run {
    lines: BTreeMap<(u64, ResidentId), Line>,
    detention: Option<(u64, &'static str)>,
    events: usize,
    withheld: usize,
    errands: Vec<(&'static str, ObligationStatus)>,
}

fn origin(world: &World, actor: ResidentId, seq: PerceptSeq) -> String {
    let Some(ev) = world.observation_event(actor, seq) else {
        return format!("#{} at the first glance", seq.0);
    };
    let t = ev.tick_ms / 1_800_000;
    let who = ev
        .actor
        .map(|id| world.residents[&id].name)
        .unwrap_or("bell");
    format!("#{} ({who}, D{} {})", seq.0, t / 48 + 1, clock(t))
}
fn proof(term: &EvidenceTerm, world: &World, actor: ResidentId) -> String {
    match term {
        EvidenceTerm::Eyewitness { seq } => format!("saw {}", origin(world, actor, *seq)),
        EvidenceTerm::Testified { seq } => format!("heard {}", origin(world, actor, *seq)),
        EvidenceTerm::DubiousSurfaceFacet { seq } => format!("inspected #{}", seq.0),
        EvidenceTerm::Deduced(gorodok::calculus::ProofTerm::PerceptLeaf(seq, _)) => {
            format!("inspected wax and cord #{}", seq.0)
        }
        EvidenceTerm::Deduced(proof) => format!("{proof:?}"),
        EvidenceTerm::Discovery {
            prior_seq,
            new_evidence,
        } => format!(
            "expected otherwise at #{} → {}",
            prior_seq.0,
            proof(new_evidence, world, actor)
        ),
    }
}
fn clock(slot: u64) -> String {
    format!("{:02}:{:02}", (slot % 48) / 2, (slot % 2) * 30)
}

fn simulate(detain: bool) -> Run {
    let mut world = build_inhabited_berezovka(WORLD_SEED_BEREZOVKA);
    let mut minds: Vec<_> = world
        .residents
        .keys()
        .map(|&id| (id, ResidentMind::berezovka(id, WORLD_SEED_BEREZOVKA)))
        .collect();
    let mut lines = BTreeMap::new();
    let mut detention = None;
    let mut withheld = 0;
    for step in 0..96 {
        let slot = step % 48;
        let time = step * 1_800_000;
        let weather = match slot {
            0 => Some((DayPart::Night, 0.0)),
            10 => Some((DayPart::Dawn, 0.0)),
            14 => Some((DayPart::Morning, 0.0)),
            24 => Some((DayPart::Midday, 0.0)),
            34 => Some((DayPart::Dusk, 5.0)),
            42 => Some((DayPart::Night, 0.0)),
            _ => None,
        };
        if let Some((day_part, rain_noise_db)) = weather {
            world
                .commit(ScheduledInput::EnvironmentalBell {
                    tick_ms: time,
                    strike_count: 1,
                    day_part,
                    rain_noise_db,
                })
                .unwrap();
        }
        for (actor, mind) in &mut minds {
            let actor = *actor;
            let log = world.visible_percepts(actor);
            let new_percepts = &log[mind.consumed()..];
            let Some(mut verb) = mind.step(new_percepts, step) else {
                continue;
            };
            if detain && actor == RES_MARFA && step == 34 {
                assert_eq!(
                    verb,
                    WorldVerb::Move {
                        via: PORTAL_CHASOVNYA_DOOR,
                        complete: true
                    }
                );
                verb = WorldVerb::Move {
                    via: PORTAL_CHASOVNYA_DOOR,
                    complete: false,
                };
                detention = Some((step, world.residents[&actor].name));
            }
            let evidence = match &verb {
                WorldVerb::Assert { proposal }
                | WorldVerb::Recite { proposal }
                | WorldVerb::Evade { proposal, .. }
                | WorldVerb::Ask { proposal }
                | WorldVerb::Pledge { proposal, .. } => {
                    let why = match &proposal.mode {
                        UtteranceMode::Honest(term) => proof(term, &world, actor),
                        UtteranceMode::Lie(spec) => format!(
                            "{:?}, {:?} of {}",
                            spec.motive,
                            spec.edit,
                            proof(spec.anchor.as_ref().unwrap(), &world, actor)
                        ),
                        UtteranceMode::Recite => {
                            let SpeechActIntent::Recite { source_seq } = proposal.act else { unreachable!() };
                            format!("read inscription #{}", source_seq.0)
                        }
                        UtteranceMode::NonAssertoric => match &verb {
                            WorldVerb::Ask { .. } => "open question".into(),
                            WorldVerb::Pledge { .. } => "delivery offered".into(),
                            WorldVerb::Evade {
                                responding_to: Some(_),
                                ..
                            } => "delivery accepted".into(),
                            _ => "no warrant for an answer".into(),
                        },
                    };
                    let why = match mind.speech_trigger() {
                        Some((seq, note)) => {
                            format!("{why} · {note} {}", origin(&world, actor, seq))
                        }
                        None => why,
                    };
                    Some((
                        match proposal.act {
                            SpeechActIntent::Recite { source_seq } => match &log[source_seq.0 as usize].observation {
                                PerceptObservation::Visual { objects, .. } => objects.iter().find_map(|o| o.inscription_text).unwrap().to_owned(),
                                PerceptObservation::Speech { lattice, .. } => lattice.debug_best_ipa(),
                                _ => unreachable!(),
                            },
                            _ => world.lexicon.wording(&proposal.act).unwrap(),
                        },
                        why,
                        proposal.mode.clone(),
                    ))
                }
                _ => None,
            };
            match world.commit(ScheduledInput::ResidentAction {
                    tick_ms: time + u64::from(actor.0),
                    actor,
                    verb,
                }) {
                Ok(_) => {}
                Err(EngineError::Epistemic(AuditRefusal::UnlicensedAmbiguousParse)) if evidence.is_some() => {
                    withheld += 1;
                    continue;
                }
                Err(e) => panic!(
                        "day {} {} {}: {e:?}",
                        step / 48 + 1,
                        clock(step),
                        world.residents[&actor].name
                    ),
            }
            if let Some((mut words, why, mode)) = evidence {
                let PhysicalEmission::Spoken { utterance, .. } =
                    &world.events.last().unwrap().emission
                else {
                    unreachable!()
                };
                if matches!(utterance.primary_act, Some(ParsedSpeechAct::Ask { .. })) {
                    words.push('?');
                }
                let discovery = matches!(
                    utterance.primary_act,
                    Some(ParsedSpeechAct::Assert {
                        stance: EpistemicStance::Mirative,
                        ..
                    })
                );
                lines.insert(
                    (step, actor),
                    Line {
                        who: world.residents[&actor].name,
                        words,
                        why,
                        discovery,
                        act: utterance.primary_act.clone(),
                        mode,
                    },
                );
            }
        }
    }
    assert!(world.percept_logs.values().all(|l| l.verify_integrity()));
    Run {
        lines,
        detention,
        events: world.events.len(),
        withheld,
        errands: world
            .ledger
            .entries()
            .values()
            .filter_map(|v| match &v.value {
                LedgerValue::Obligation(ob) => {
                    Some((world.residents[&ob.promisor].name, ob.status))
                }
                _ => None,
            })
            .collect(),
    }
}

/// Find a clue using just the two second-morning dialogues: someone gives an
/// unmarked account and another speaker subsequently names them as its source.
fn morning_clue(a: &Run, b: &Run) -> Option<String> {
    let morning = |step: u64| (60..78).contains(&step);
    for (&(step, _), line) in &a.lines {
        if !morning(step) {
            continue;
        }
        let Some(ParsedSpeechAct::Assert {
            proposition,
            source_kind: EvidentialSource::Direct,
            ..
        }) = &line.act
        else {
            continue;
        };
        if proposition.subject.is_none() || !proposition.polarity {
            continue;
        }
        for (&(later, _), relay) in &a.lines {
            if later < step || !morning(later) || line.who == relay.who {
                continue;
            }
            if !matches!(&relay.act,Some(ParsedSpeechAct::Assert{proposition:p,source_kind:EvidentialSource::NamedReport(n),..}) if p==proposition && *n==line.who)
            {
                continue;
            }
            if b.lines.iter().any(|(&(s, _), l)| {
                morning(s) && (l.act == relay.act || (l.who == line.who && l.act == line.act))
            }) {
                continue;
            }
            return Some(format!("At {} in A, {} says «{}». At {}, {} names the source aloud with «{}». B’s second morning loses both lines, pointing to {} as the missing witness.",clock(step),line.who,line.words,clock(later),relay.who,relay.words,line.who));
        }
    }
    None
}

fn report(a: &Run, b: &Run) -> String {
    let mut out = String::from("# Berezovka • witness erasure\n\n");
    writeln!(out,"Two 48-hour runs, midnight to midnight. Seed `{WORLD_SEED_BEREZOVKA:#x}`. Read the second morning before opening the event record. A dash means that resident said nothing in that half-hour.\n").unwrap();
    let keys: BTreeSet<_> = a.lines.keys().chain(b.lines.keys()).copied().collect();
    let text = |l: Option<&Line>| l.map_or("—", |l| l.words.as_str()).to_string();
    for (title, range) in [
        ("Day 2 • morning through midday", 60..78),
        ("Day 1 • dusk and evening", 32..46),
    ] {
        writeln!(
            out,
            "## {title}\n\n| Time | Speaker | A | B |\n|---|---|---|---|"
        )
        .unwrap();
        for key in keys.iter().filter(|(s, _)| range.contains(s)) {
            let left = a.lines.get(key);
            let right = b.lines.get(key);
            if text(left) == text(right) && !left.is_some_and(|l| l.discovery) {
                continue;
            }
            writeln!(
                out,
                "| {} | {} | {} | {} |",
                clock(key.0),
                left.or(right).unwrap().who,
                text(left),
                text(right)
            )
            .unwrap();
        }
        out.push('\n');
    }
    let (step, name) = b.detention.unwrap();
    writeln!(out,"## Event record\n\nAt {} on day 1, {name}’s departure from the chapel completed in A. In B the same move stopped at the threshold for one half-hour. Both controllers continued from their own observations. A committed {} events and B committed {}.\n",clock(step),a.events,b.events).unwrap();
    if let Some(clue) = morning_clue(a, b) {
        writeln!(out, "{clue}\n").unwrap();
    }
    writeln!(out, "The speaker gate withheld {} ambiguous performances in A and {} in B; none entered a listener's log.\n", a.withheld, b.withheld).unwrap();
    let inspection = |l: &Line| matches!(&l.mode,UtteranceMode::Honest(EvidenceTerm::Discovery{new_evidence,..}) if matches!(new_evidence.as_ref(),EvidenceTerm::Deduced(_)|EvidenceTerm::Eyewitness{..}));
    let mut discoveries = BTreeSet::new();
    for (&(time, actor), line) in &a.lines {
        if !(60..78).contains(&time) || !inspection(line) || discoveries.contains(&actor) {
            continue;
        }
        if let Some(((s, _), other)) = b.lines.iter().find(|((s, id), l)| {
            (60..78).contains(s) && *id == actor && l.act == line.act && inspection(l)
        }) {
            discoveries.insert(actor);
            writeln!(out,"At {} in A and {} in B, {} says «{}». The physical warrants are {} in A and {} in B.\n",clock(time),clock(*s),line.who,line.words,line.why,other.why).unwrap();
        }
    }
    for (label, run) in [("A", a), ("B", b)] {
        if let Some(((s, _), line)) = run
            .lines
            .iter()
            .find(|(_, l)| matches!(&l.mode, UtteranceMode::Lie(_)))
        {
            writeln!(
                out,
                "In {label} on day {} at {}, {} answers «{}». The private record gives {}.\n",
                s / 48 + 1,
                clock(*s),
                line.who,
                line.words,
                line.why
            )
            .unwrap();
        }
    }
    for (courier, status) in &a.errands {
        if b.errands.contains(&(*courier, *status)) {
            writeln!(
                out,
                "The bell recorded {status:?} for {courier}’s errand in both runs.\n"
            )
            .unwrap();
        }
    }
    out.push_str("Local numbers below belong to the speaker in the indicated run.\n\n| Day · time | Speaker | Warrant in A | Warrant in B |\n|---|---|---|---|\n");
    for key in &keys {
        if !(32..46).contains(&key.0) && !(60..78).contains(&key.0) {
            continue;
        }
        let l = a.lines.get(key);
        let r = b.lines.get(key);
        if text(l) == text(r) && !l.is_some_and(|l| l.discovery) {
            continue;
        }
        writeln!(
            out,
            "| {} · {} | {} | {} | {} |",
            key.0 / 48 + 1,
            clock(key.0),
            l.or(r).unwrap().who,
            l.map_or("—", |l| &l.why),
            r.map_or("—", |l| &l.why)
        )
        .unwrap();
    }
    out.push_str("\nReproduce with `cargo run --bin gorodok -- erasure-diff`.\n");
    out
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_transcript_replays_from_two_fresh_populations() {
        let a = simulate(false);
        let b = simulate(true);
        let output = report(&a, &b);
        let published =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/ERASURE_DIFF.md"))
                .unwrap();
        assert_eq!(published, output);
        assert!(morning_clue(&a, &b).is_some());
        let before = |r: &Run| {
            r.lines
                .iter()
                .filter(|((s, _), _)| *s < 34)
                .map(|(k, l)| (*k, l.words.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(before(&a), before(&b));
        for r in [&a, &b] {
            assert!(r
                .lines
                .values()
                .any(|l| matches!(l.mode, UtteranceMode::Recite { .. })));
            assert!(r.lines.values().any(|l| l.discovery));
        }
        assert!(a
            .lines
            .values()
            .chain(b.lines.values())
            .any(|l| matches!(&l.mode,UtteranceMode::Lie(s) if s.anchor.is_some())));
    }
}
