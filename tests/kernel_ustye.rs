//! The kernel run on town files. Nothing here builds a world in Rust: both towns are
//! read from `towns/`, and what is asserted is what the residents did on their own.
use gorodok::kernel::logic::{Ctx, Proof, ProofError, Refusal, Warrant};
use gorodok::kernel::run::{Census, Reading, Sim};
use gorodok::kernel::speech::{Act, Grade};
use gorodok::kernel::world::{Record, Seen};
use gorodok::kernel::{Sym, Town};
use std::sync::Arc;

fn ustye() -> Arc<Town> {
    Arc::new(Town::parse(include_str!("../towns/ustye.toml")).expect("the town file is valid"))
}

fn zaimka() -> Arc<Town> {
    Arc::new(Town::parse(include_str!("../towns/zaimka.toml")).expect("the town file is valid"))
}

fn run(town: Arc<Town>, seed: u64, days: u32) -> Sim {
    let mut sim = Sim::new(town, seed);
    sim.run(days);
    sim
}

/// The speaker's log as it stood just before utterance `index` of the record.
fn log_before<'a>(sim: &'a Sim, index: usize) -> (Sym, &'a [gorodok::kernel::world::Percept]) {
    let Record::Speech { speaker, act, when, .. } = &sim.world.record[index] else {
        panic!("not an utterance");
    };
    // The nth utterance of this speaker in the record is its nth `Spoke` percept.
    let nth = sim.world.record[..index]
        .iter()
        .filter(|r| matches!(r, Record::Speech { speaker: s, .. } if s == speaker))
        .count();
    let log = &sim.world.logs[speaker];
    let spoke = log
        .iter()
        .filter(|p| matches!(p.what, Seen::Spoke { .. }))
        .nth(nth)
        .expect("every utterance is in its speaker's log");
    assert!(matches!(&spoke.what, Seen::Spoke { act: a, .. } if a == act) && spoke.when == *when);
    (*speaker, &log[..spoke.seq as usize])
}

#[test]
fn over_forty_runs_honest_speech_is_true_and_the_three_things_happen() {
    let mut total = Census::default();
    for seed in 1..=40 {
        let sim = run(ustye(), seed, 8);
        total += Reading { sim: &sim }.census();
    }
    // The law: nobody honest is ever stopped, and nothing vouched for is false.
    assert_eq!(total.refused, 0, "{total:?}");
    assert!(total.vouched > 1000 && total.vouched_false == 0, "{total:?}");
    // Hearsay is allowed to be false; that is what a rumour is.
    assert!(total.hearsay_false > 0 && total.mutated_chains > 0, "{total:?}");
    assert!(total.misheard_by_dialect > 0, "{total:?}");
    assert!(total.lies > 0 && total.caught_by_own_eyes + total.caught_by_testimony > 0, "{total:?}");
    assert_eq!(total.accused_wrongly, 0, "{total:?}");
}

#[test]
fn the_gate_admits_exactly_what_the_speakers_log_supports() {
    let mut raised = 0;
    let mut dropped = 0;
    let mut feigned = 0;
    for seed in [3, 24, 25] {
        let sim = run(ustye(), seed, 8);
        let town = &sim.world.town;
        for (index, warrant) in &sim.warrants {
            let Record::Speech { act, lie, .. } = &sim.world.record[*index] else {
                continue;
            };
            let (me, log) = log_before(&sim, *index);
            let ctx = Ctx { town, me, log, heard: &sim.minds[&me].heard };
            // Admitted as honest if and only if licensed; a logged lie is never licensed.
            assert_eq!(ctx.license(act, warrant.as_ref()).is_ok(), lie.is_none(), "{act:?}");
            if *act == Act::Dunno && lie.is_some() {
                assert_eq!(ctx.license(act, None), Err(Refusal::KnowsBetter));
                feigned += 1;
            }
            let (Act::Assert { frame, grade, doubt }, Some(Warrant::Heard(_)), None) = (act, warrant, lie)
            else {
                continue;
            };
            // Teeth: hearsay passed off as one's own knowledge, and doubt left out.
            let own = Act::Assert { frame: *frame, grade: Grade::Direct, doubt: *doubt };
            assert_eq!(ctx.license(&own, warrant.as_ref()), Err(Refusal::GradeEscalated));
            raised += 1;
            if *doubt {
                let sure = Act::Assert { frame: *frame, grade: *grade, doubt: false };
                assert_eq!(ctx.license(&sure, warrant.as_ref()), Err(Refusal::DoubtDropped));
                dropped += 1;
            }
            // What was heard as mere talk cannot be pinned on a named person.
            if *grade == Grade::Anonymous {
                for who in town.residents.keys() {
                    let pinned = Act::Assert { frame: *frame, grade: Grade::Named(*who), doubt: *doubt };
                    if ctx.license(&pinned, warrant.as_ref()).is_ok() {
                        // Allowed only when that very person said it as their own.
                        let (voice, hearing) = ctx.hearing(match warrant { Some(Warrant::Heard(s)) => *s, _ => unreachable!() }).unwrap();
                        assert_eq!(voice, Some(*who));
                        assert!(hearing.entailed(frame, Grade::Direct.rank(), true) > 0.0);
                    }
                }
            }
        }
    }
    assert!(raised > 100 && dropped > 0, "{raised} {dropped} {feigned}");
}

#[test]
fn a_false_alibi_is_proved_from_two_peoples_words_and_not_from_one() {
    // Runs where the one who caught the liar saw nothing of it themselves. They are
    // rare (a handful in two hundred runs), so look until two are found.
    let mut seen = Vec::new();
    for seed in 100..=200 {
        if seen.len() >= 2 {
            break;
        }
        let sim = run(ustye(), seed, 8);
        let reading = Reading { sim: &sim };
        for a in reading.accusations() {
            let Proof::FalseAlibi { claim, against } = &a.proof else { continue };
            assert!(a.true_lie);
            let (me, log) = (a.accuser, &sim.world.logs[&a.accuser][..]);
            let ctx = Ctx { town: &sim.world.town, me, log, heard: &sim.minds[&me].heard };
            let j = ctx.check(&a.proof).unwrap();
            // Teeth: nothing at all against an alibi proves nothing.
            let none = Proof::FalseAlibi { claim: *claim, against: vec![] };
            assert_eq!(ctx.check(&none), Err(ProofError::NotIndependent));
            if j.own_eyes {
                continue;
            }
            seen.push(seed);
            assert!(j.trust.len() >= 2 && !j.trust.contains(&a.accused));
            // Teeth: the word of any one witness alone is one word against another.
            let mut by_witness: std::collections::BTreeMap<Sym, Vec<Proof>> = Default::default();
            for one in against {
                let w = ctx.check(one).unwrap().trust;
                assert_eq!(w.len(), 1);
                by_witness.entry(*w.iter().next().unwrap()).or_default().push(one.clone());
            }
            for proofs in by_witness.into_values() {
                let alone = Proof::FalseAlibi { claim: *claim, against: proofs };
                assert_eq!(ctx.check(&alone), Err(ProofError::NotIndependent));
            }
        }
    }
    println!("caught on testimony alone in seeds {seen:?}");
    assert!(!seen.is_empty());
}

#[test]
fn she_could_have_known_depends_on_where_she_stood_and_the_light() {
    let sim = run(ustye(), 3, 6);
    let town = &sim.world.town;
    let take = town.sym("take").unwrap();
    let a = &town.actions[&take];
    let mut outcomes = [0u32; 3];
    for (me, log) in &sim.world.logs {
        let ctx = Ctx { town, me: *me, log, heard: &sim.minds[me].heard };
        for p in log.iter() {
            for f in gorodok::kernel::logic::facts(town, *me, p) {
                // Others I saw, and myself: where I stood bounds what I could know too.
                if f.pred != town.at || !f.positive {
                    continue;
                }
                let (stood, t) = (f.place.unwrap(), f.when.unwrap());
                // Something done to each thing in town at that moment: could the
                // person I saw have seen it?
                for thing in town.things.values().filter(|th| a.kinds().contains(&th.kind)) {
                    let (obj, obl) = a.slots(Some(thing.kind));
                    let event = gorodok::kernel::Frame {
                        subj: None,
                        pred: take,
                        aspect: gorodok::russian::VerbalAspect::Perfective,
                        obj,
                        obl,
                        place: Some(thing.at),
                        when: Some(t),
                        positive: true,
                    };
                    let access = Proof::Access { present: Box::new(Proof::Saw(p.seq, f)), event };
                    let line = town.clarity(stood, thing.at);
                    let light = town.light(thing.at, t.part) * line;
                    match ctx.check(&access) {
                        Ok(_) => {
                            assert!(line > 0.0 && light >= town.see_light);
                            outcomes[0] += 1;
                        }
                        Err(ProofError::TooDark) => {
                            assert!(line > 0.0 && light < town.see_light);
                            outcomes[1] += 1;
                        }
                        Err(ProofError::NotInView) => {
                            assert!(line == 0.0);
                            outcomes[2] += 1;
                        }
                        other => panic!("{other:?}"),
                    }
                    // Teeth: the same sighting at another moment places nobody.
                    let later = gorodok::kernel::When { day: t.day + 1, part: t.part };
                    let moved = Proof::Access {
                        present: Box::new(Proof::Saw(p.seq, f)),
                        event: gorodok::kernel::Frame { when: Some(later), ..event },
                    };
                    assert_eq!(ctx.check(&moved), Err(ProofError::WrongPremise));
                }
            }
        }
    }
    println!("could have known {}, too dark {}, not in view {}", outcomes[0], outcomes[1], outcomes[2]);
    assert!(outcomes.iter().all(|n| *n > 0), "{outcomes:?}");
}

#[test]
fn a_second_town_runs_from_its_file_alone() {
    let mut total = Census::default();
    for seed in 1..=20 {
        let sim = run(zaimka(), seed, 10);
        let town = &sim.world.town;
        // Honey is only ever moved, so there is always as much of it as at the start.
        let honey = town.sym("honey").unwrap();
        let now: i64 = sim.world.holds.iter().filter(|((_, q), _)| *q == honey).map(|(_, n)| *n).sum();
        assert_eq!(now, 7);
        total += Reading { sim: &sim }.census();
    }
    assert_eq!((total.refused, total.vouched_false, total.accused_wrongly), (0, 0, 0), "{total:?}");
    assert!(total.deeds > 100 && total.vouched > 50 && total.lies > 0, "{total:?}");
}
