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
        EvidenceTerm::Deduced {
            rule:
                DeductionRule::StateChangeBetween {
                    earlier_seq,
                    later_seq,
                    object_kind,
                },
        } => format!(
            "{object_kind} changed between #{} and #{}",
            earlier_seq.0, later_seq.0
        ),
        EvidenceTerm::Deduced {
            rule: DeductionRule::TamperedSeal { seal_seq, .. },
        } => format!("inspected wax and cord #{}", seal_seq.0),
        EvidenceTerm::Deduced { rule } => format!("{rule:?}"),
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
                        UtteranceMode::Recite { source_seq } => {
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
                        proposal.stress_marked_russian.clone(),
                        why,
                        proposal.mode.clone(),
                    ))
                }
                _ => None,
            };
            world
                .commit(ScheduledInput::ResidentAction {
                    tick_ms: time + u64::from(actor.0),
                    actor,
                    verb,
                })
                .unwrap_or_else(|e| {
                    panic!(
                        "day {} {} {}: {e:?}",
                        step / 48 + 1,
                        clock(step),
                        world.residents[&actor].name
                    )
                });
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
    let inspection = |l: &Line| matches!(&l.mode,UtteranceMode::Honest(EvidenceTerm::Discovery{new_evidence,..}) if matches!(new_evidence.as_ref(),EvidenceTerm::Deduced{..}|EvidenceTerm::Eyewitness{..}));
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
    out.push_str("\nReproduce with `cargo run --release --bin gorodok`. Use `-- --transcript A` or `-- --transcript B` to read all 48 hours.\n");
    out
}
fn main() {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => print!("{}", report(&simulate(false), &simulate(true))),
        [flag, world] if flag == "--transcript" && (world == "A" || world == "B") => {
            for ((s, _), line) in simulate(world == "B").lines {
                println!(
                    "D{} {}  {}  «{}»  {}",
                    s / 48 + 1,
                    clock(s),
                    line.who,
                    line.words,
                    line.why
                );
            }
        }
        _ => {
            eprintln!("Usage: gorodok [--transcript A|B]");
            std::process::exit(2);
        }
    }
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
