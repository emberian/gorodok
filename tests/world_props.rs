//! Each generated command consumes the world left by the previous command. Rejections
//! and physical attempts are distinct outcomes; neither may destroy conserved stock.
use gorodok::epistemic::*;
use gorodok::ledger::*;
use gorodok::mind::ResidentMind;
use gorodok::percept::*;
use gorodok::phoneme::IntonationContour::*;
use gorodok::russian::{ActionPredicate, ClaimProposition, EpistemicStance, EvidentialSource, LexicalEntity, QuestionKind, VerbalAspect};
use gorodok::town::*;
use gorodok::world::*;
use proptest::prelude::*;

fn speech(act: SpeechActIntent, mode: UtteranceMode) -> ProposedUtterance {
    ProposedUtterance {
        act,
        mode,
        contour: Ik1Declarative,
    }
}
fn generated_world(seed: u64, edges: &[(u8, u8, bool)], hidden: Option<u8>) -> World {
    let station = build_berezovka_world();
    let mut ledger = WorldLedger::new();
    for (&key, entry) in station.ledger.entries() {
        let mut value = entry.value.clone();
        match &mut value {
            LedgerValue::Portal(portal) => {
                let (a, b, open) = edges[portal.id.0 as usize - 1];
                portal.place_a = PlaceId(1 + u32::from(a) % 6);
                portal.place_b = PlaceId(1 + (portal.place_a.0 + u32::from(b) % 5) % 6);
                portal.aperture = if open {
                    ApertureState::Open
                } else {
                    ApertureState::Closed
                };
                if hidden.is_some() {
                    if portal.id != PORTAL_SHUTTER {
                        continue;
                    }
                    portal.place_a = PLACE_KONTORA;
                    portal.place_b = PLACE_GORNITSA;
                    portal.aperture = ApertureState::Shuttered;
                }
            }
            LedgerValue::ResidentPlace(place) if hidden.is_some() => {
                *place = if key == LedgerKey::ResidentPlace(RES_PYOTR) {
                    PLACE_KONTORA
                } else {
                    PLACE_KUZNITSA
                };
                if key == LedgerKey::ResidentPlace(RES_DUNYA) {
                    *place = PLACE_GORNITSA;
                }
                if key == LedgerKey::ResidentPlace(RES_NIKITA) && hidden != Some(0) {
                    *place = PLACE_LAVKA;
                }
            }
            LedgerValue::Thing(t) if t.id == THING_BLANK_KEY && hidden.is_some() => {
                t.custody = Custody::AtPlace(if hidden == Some(0) {
                    PLACE_KUZNITSA
                } else {
                    PLACE_LAVKA
                });
            }
            _ => {}
        }
        ledger.insert_genesis(key, value, EventId::GENESIS).unwrap();
    }
    World::new(seed, DayPart::Morning, None, ledger, berezovka_residents()).unwrap()
}
fn action(
    w: &mut World,
    step: u64,
    id: ResidentId,
    verb: WorldVerb,
) -> Result<EventId, EngineError> {
    w.commit(ScheduledInput::ResidentAction {
        tick_ms: step,
        actor: id,
        verb,
    })
}
fn command(w: &World, actor: ResidentId, op: u8, arg: u8, flags: u8, step: u64) -> WorldVerb {
    let item = ThingId(u64::from(arg % 16 + 1));
    let offer = OBLIGATION_MARFA_SCROLL;
    let v = WorldVerb::Evade {
        proposal: speech(SpeechActIntent::Evade, UtteranceMode::NonAssertoric),
        responding_to: None,
    };
    match op {
        0 => WorldVerb::Move {
            via: PortalId(u32::from(arg % 6 + 1)),
            complete: flags % 4 != 0,
        },
        1 => WorldVerb::Take { item },
        2 => WorldVerb::Put {
            item,
            into_container: (flags % 2 == 0).then_some(THING_SUNDUK),
        },
        3 => WorldVerb::Alter {
            target: Some(if arg % 2 == 0 {
                THING_SUMA
            } else {
                THING_SUNDUK
            }),
            op: match flags % 6 {
                0 => AlterOp::OpenContainer,
                1 => AlterOp::CloseContainer,
                2 => AlterOp::SeparateSeal {
                    new_remnant_id: ThingId(100 + step),
                },
                3 => AlterOp::ApplySeal {
                    wax_stock: THING_STATION_WAX,
                    die: THING_OFFICIAL_DIE,
                    wax_units: u16::from(arg % 5),
                },
                4 => AlterOp::ImpressKeyInWax {
                    key: THING_OFFICIAL_KEY,
                    wax_stock: THING_STATION_WAX,
                    new_impression_id: ThingId(100 + step),
                },
                _ => AlterOp::LockOrUnlock {
                    key: if arg % 3 == 0 {
                        THING_OFFICIAL_KEY
                    } else {
                        item
                    },
                    set_locked: false,
                },
            },
        },
        4 => WorldVerb::Inspect {
            target: item,
            instrument: (flags % 2 == 0).then_some(THING_SEAL_LOUPE),
        },
        5 => WorldVerb::GrantRight {
            right: RIGHT_POSTMASTER_SEAL,
            to: RES_MARFA,
            mode: GrantMode::IssueChild,
            minted_child_id: Some(RightId(99)),
        },
        6 => WorldVerb::Pledge {
            obligation_id: offer,
            addressee: RES_MARFA,
            spec: ObligationSpec::CustodyAt {
                item: THING_VERSE_SCROLL,
                target_place: PLACE_KONTORA,
            },
            deadline_bell: 1,
            proposal: speech(SpeechActIntent::Pledge { promisor: "Марфа", object: Some(LexicalEntity::ObjectKind("письмо")), place: Some(LexicalEntity::PlaceKind("контора")) }, UtteranceMode::NonAssertoric),
        },
        7 => WorldVerb::Fulfill {
            obligation_id: offer,
        },
        8 => WorldVerb::Assert {
            proposal: speech(
                SpeechActIntent::Assert { proposition: ClaimProposition::episode(None, ActionPredicate::SealIntact, VerbalAspect::Perfective, Some("сума"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                UtteranceMode::Honest(EvidenceTerm::Eyewitness {
                    seq: w
                        .visible_percepts(actor)
                        .first()
                        .map_or(PerceptSeq(0), |p| p.seq),
                }),
            ),
        },
        9 => WorldVerb::Ask {
            proposal: ProposedUtterance {
                contour: Ik2WhOrEmphasis,
                ..speech(SpeechActIntent::Ask { kind: QuestionKind::Who, focus: Some(ClaimProposition::episode(None, ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true)) }, UtteranceMode::NonAssertoric)
            },
        },
        10 => v,
        _ => {
            let source = w.visible_percepts(actor).iter().find_map(|p| {
                if let PerceptObservation::Visual { objects, .. } = &p.observation {
                    objects
                        .iter()
                        .find_map(|o| o.inscription_text.map(|text| (text, p.seq)))
                } else {
                    None
                }
            });
            let (_, seq) = source.unwrap_or((PUSHKIN_VERSE_LINE, PerceptSeq(0)));
            WorldVerb::Recite {
                proposal: speech(SpeechActIntent::Recite { source_seq: seq }, UtteranceMode::Recite),
            }
        }
    }
}
fn verify(w: &World, wax: u64, silver: u64) {
    assert_eq!(
        (
            w.ledger.current_wax_units(),
            w.ledger.current_silver_kopeks()
        ),
        (wax, silver)
    );
    w.ledger.verify_conservation().unwrap();
    assert!(w
        .events
        .iter()
        .all(|e| e.actual_reads.is_subset(&e.declared_reads)));
    for log in w.percept_logs.values() {
        assert!(log
            .visible_slice()
            .iter()
            .enumerate()
            .all(|(i, p)| p.seq.0 as usize == i));
        assert!(log.verify_integrity());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    #[test]
    fn verbs_compose_on_generated_routes(seed in any::<u64>(), edges in prop::collection::vec((0u8..6,0u8..5,any::<bool>()),5),
        steps in prop::collection::vec((0u8..12,1u32..13,any::<u8>(),any::<u8>()),8..40)){
        let mut w=generated_world(seed,&edges,None);
        let (wax,silver)=(w.ledger.current_wax_units(),w.ledger.current_silver_kopeks());
        for (i,(op,id,a,b)) in steps.into_iter().enumerate(){
            let actor=ResidentId(id);
            let verb=command(&w,actor,op,a,b,i as u64);
            let before=w.ledger.state_digest();
            let count=w.events.len();
            if let Err(e)=action(&mut w,i as u64,actor,verb){
                prop_assert!(!matches!(e,EngineError::Ledger(LedgerRefusal::UndeclaredRead(_))));
                prop_assert_eq!(w.ledger.state_digest(),before);
                prop_assert_eq!(w.events.len(),count);
            }
            verify(&w,wax,silver);
        }
    }

    #[test]
    fn hidden_actors_items_and_events_cannot_change_a_resident_turn(seed in any::<u64>(), actions in prop::collection::vec(any::<bool>(),1..12)){
        let edges=vec![(0,0,false);5];
        let mut a=generated_world(seed,&edges,Some(0));
        let mut b=generated_world(seed,&edges,Some(1));
        let mut ma=ResidentMind::berezovka(RES_PYOTR,seed);
        let mut mb=ResidentMind::berezovka(RES_PYOTR,seed);
        for (i,take) in actions.into_iter().enumerate(){
            let hidden=if take{WorldVerb::Take{item:THING_BLANK_KEY}}else{WorldVerb::Inspect{target:THING_LOCKSMITH_FILE,instrument:None}};
            action(&mut b,i as u64*100,RES_FYODOR,hidden).unwrap();
            // Both hear the same subsequent sound through a shutter after B alone gained a hidden event.
            let common=WorldVerb::Evade{proposal:speech(SpeechActIntent::Evade,UtteranceMode::NonAssertoric),responding_to:None};
            let deliver = |w: &mut World| action(w,i as u64*100+1,RES_DUNYA,common.clone()).map(|_| ());
            let ra = deliver(&mut a);
            prop_assert_eq!(&ra, &deliver(&mut b));
            prop_assert!(ra.is_ok() || ra == Err(EngineError::Epistemic(AuditRefusal::UnlicensedAmbiguousParse)));
            let la=a.visible_percepts(RES_PYOTR); let lb=b.visible_percepts(RES_PYOTR);
            prop_assert_eq!(la,lb);
            let va=ma.step(&la[ma.consumed()..],12+i as u64);
            let vb=mb.step(&lb[mb.consumed()..],12+i as u64);
            prop_assert_eq!(&va,&vb);
            if let Some(v)=va {
                let respond = |w: &mut World| action(w,i as u64*100+2,RES_PYOTR,v.clone()).map(|_| ());
                prop_assert_eq!(respond(&mut a), respond(&mut b));
                prop_assert_eq!(a.visible_percepts(RES_PYOTR), b.visible_percepts(RES_PYOTR));
            }
        }
    }
}

#[test]
fn a_real_seal_becomes_a_remnant_and_can_be_replaced_from_stock() {
    let mut w = build_berezovka_world();
    for (i, op) in [
        AlterOp::SeparateSeal {
            new_remnant_id: THING_BROKEN_SEAL_REMNANT,
        },
        AlterOp::ApplySeal {
            wax_stock: THING_STATION_WAX,
            die: THING_OFFICIAL_DIE,
            wax_units: 2,
        },
    ]
    .into_iter()
    .enumerate()
    {
        action(
            &mut w,
            i as u64,
            RES_PYOTR,
            WorldVerb::Alter {
                target: Some(THING_SUMA),
                op,
            },
        )
        .unwrap();
        assert!(!w.events.last().unwrap().attempted_only);
        verify(&w, 10, 120);
    }
    assert_eq!(
        w.ledger
            .thing(THING_BROKEN_SEAL_REMNANT)
            .unwrap()
            .wax_units(),
        2
    );
    assert_eq!(w.ledger.thing(THING_STATION_WAX).unwrap().wax_units(), 2);
}
