use gorodok::calculus::*;
use gorodok::ledger::DieMarkId;
use gorodok::percept::*;
use gorodok::phoneme::IntonationContour;
use gorodok::russian::{
    synthesize_russian_lattice, ClaimProposition, DialectProfile, LexicalEntity,
};
use EpistemicFormula as F;
use ProofTerm as T;

const ROOM: &str = "контора";
const BOX: &str = "сундук";
const BAG: &str = "сума";
const ANNA: &str = "Анна";
const BORIS: &str = "Борис";
const GUARD: &str = "Марфа";
const LANDMARK: &str = "изразец";

fn endowment() -> ResidentEndowment {
    ResidentEndowment {
        acquaintances: [ANNA, BORIS, GUARD]
            .map(|name| AcquaintancePrior {
                name,
                typical_coat: "тулуп",
                stature: "средний",
                voice_register: PitchRegister::Baritone,
            })
            .into(),
        places: vec![ROOM],
        rooms: [(
            ROOM,
            RoomSurvey {
                landmark: LANDMARK,
                portals: [("door", "door counter"), ("shutter", "shutter counter")].into(),
                fixtures: [BOX].into(),
                witness_recognition: [(GUARD, [ANNA].into())].into(),
            },
        )]
        .into(),
    }
}
fn label(kind: &'static str) -> ObjectFacetCue {
    ObjectFacetCue {
        apparent_kind: kind,
        mouth_open: None,
        seal: None,
        cord_nicked: None,
        broken_remnant_mark: None,
        inscription_text: None,
    }
}
fn person(name: &'static str) -> VisualActorCue {
    VisualActorCue::observe(name, "тулуп", "средний", 0.99, false)
}
fn frame(seq: u32, doors: &'static str, shutters: &'static str) -> InhabitantPercept {
    InhabitantPercept {
        seq: PerceptSeq(seq),
        day_part: None,
        place_cue: PlaceCue {
            archetype: ROOM,
            indoor: true,
            light_level: 0.9,
        },
        observation: PerceptObservation::Visual {
            actors: vec![person(ANNA)],
            objects: vec![
                label(LANDMARK),
                ObjectFacetCue {
                    mouth_open: Some(seq == 4),
                    ..label(BOX)
                },
                ObjectFacetCue {
                    inscription_text: Some(doors),
                    ..label("door counter")
                },
                ObjectFacetCue {
                    inscription_text: Some(shutters),
                    ..label("shutter counter")
                },
            ],
            transition: VisualTransitionKind::StaticPresence,
            actor_cue_index: None,
        },
    }
}
fn room_log() -> Vec<InhabitantPercept> {
    (0..=4).map(|i| frame(i, "8/3", "2/1")).collect()
}
fn leaf(n: u32, c: CueSelector) -> T {
    T::PerceptLeaf(PerceptSeq(n), c)
}
fn endpoint() -> T {
    T::EndpointStateChange {
        closed_proof: Box::new(leaf(
            0,
            CueSelector::Facet(BOX, FacetAtom::MouthOpen(false)),
        )),
        open_proof: Box::new(leaf(4, CueSelector::Facet(BOX, FacetAtom::MouthOpen(true)))),
    }
}
fn watch(portal: PortalRef, start: u32, end: u32) -> T {
    T::CounterDelta {
        before: Box::new(leaf(start, CueSelector::Counter(portal))),
        after: Box::new(leaf(end, CueSelector::Counter(portal))),
    }
}
fn exclusion(watches: Vec<T>, eliminations: Vec<T>) -> T {
    T::SoundRoomExclusion {
        exists: Box::new(endpoint()),
        occupants: Box::new(leaf(0, CueSelector::Occupants)),
        localized_event: None,
        suspect: ANNA,
        watches,
        eliminations,
    }
}
fn window() -> TimeSpan {
    TimeSpan {
        start: PerceptSeq(0),
        end: PerceptSeq(4),
    }
}
fn full_watch() -> Vec<T> {
    // Deliberately out of order. Coverage is a union of closed intervals.
    vec![
        watch("door", 2, 4),
        watch("shutter", 0, 4),
        watch("door", 0, 2),
    ]
}
#[test]
fn a_glimpse_is_not_a_continuous_watch_of_every_portal() {
    let log = room_log();
    let e = endowment();
    assert_eq!(
        check_proof(&log, &e, &endpoint()).unwrap().conclusion,
        F::ExistsActor(Pred::Open, BOX, window())
    );
    for watches in [
        vec![],
        vec![watch("door", 0, 4)],
        vec![
            watch("door", 0, 1),
            watch("door", 2, 4),
            watch("shutter", 0, 4),
        ],
    ] {
        assert_eq!(
            check_proof(&log, &e, &exclusion(watches, vec![])),
            Err(ProofError::UnmonitoredIntervalOrPortal)
        );
    }
    let j = check_proof(&log, &e, &exclusion(full_watch(), vec![])).unwrap();
    assert_eq!(
        j.conclusion,
        F::Did(Some(ANNA), Pred::Open, BOX, Aspect::Perfective, window())
    );
    assert!(j
        .assumptions
        .contains(&TrustAssumption::ContinuousRegister("shutter")));
    let mut entered = log;
    entered[4] = frame(4, "9/3", "2/1");
    assert_eq!(
        check_proof(&entered, &e, &exclusion(full_watch(), vec![])),
        Err(ProofError::UnmonitoredIntervalOrPortal)
    );
}
#[test]
fn each_additional_candidate_requires_an_elimination() {
    let mut log = room_log();
    if let PerceptObservation::Visual { actors, .. } = &mut log[0].observation {
        actors.push(person(BORIS));
    }
    let e = endowment();
    assert_eq!(
        check_proof(&log, &e, &exclusion(full_watch(), vec![])),
        Err(ProofError::UneliminatedCandidate)
    );
    // Being absent from somebody's list of usual suspects is not an alibi. The only
    // eliminations are a place elsewhere or a witness who would have known.
    let vacuous = T::ImpliesIntro {
        hypothesis: F::Did(Some(BORIS), Pred::Open, BOX, Aspect::Perfective, window()),
        body: Box::new(leaf(0, CueSelector::Presence(ANNA))),
    };
    assert_eq!(
        check_proof(&log, &e, &vacuous),
        Err(ProofError::VacuousHypothesis)
    );
    assert_eq!(
        check_proof(&log, &e, &exclusion(full_watch(), vec![leaf(0, CueSelector::Presence(BORIS))])),
        Err(ProofError::MismatchedPremise)
    );
}
#[test]
fn optics_and_local_object_identity_constrain_leaves() {
    let mut log = room_log();
    let m = DieMarkId(9);
    let proof = leaf(0, CueSelector::Facet(BOX, FacetAtom::ResolvedMark(m)));
    if let PerceptObservation::Visual { objects, .. } = &mut log[0].observation {
        objects[1].seal = Some(ObservedSealCue::IntactWax {
            resolved_mark: None,
        });
    }
    assert_eq!(
        check_proof(&log, &endowment(), &proof),
        Err(ProofError::CueUnavailable)
    );
    if let PerceptObservation::Visual { objects, .. } = &mut log[0].observation {
        objects[1].seal = Some(ObservedSealCue::IntactWax {
            resolved_mark: Some(m),
        });
    }
    assert!(check_proof(&log, &endowment(), &proof).is_ok());
    log[0].place_cue.light_level = 0.2;
    assert_eq!(
        check_proof(&log, &endowment(), &proof),
        Err(ProofError::CueUnavailable)
    );
    log[0].place_cue.light_level = 0.9;
    if let PerceptObservation::Visual { objects, .. } = &mut log[4].observation {
        objects.push(label(BOX));
    }
    assert_eq!(
        check_proof(&log, &endowment(), &endpoint()),
        Err(ProofError::AmbiguousReference)
    );
}
const SCENE: PerceptSeq = PerceptSeq(1);
fn theft(who: Option<EntityRef>) -> F {
    F::Did(who, Pred::Take, BAG, Aspect::Perfective, TimeSpan::at(SCENE))
}
/// Everyone is counted in good light before the lamp is turned down.
fn roll_call() -> InhabitantPercept {
    let mut p = frame(0, "0/0", "0/0");
    if let PerceptObservation::Visual { actors, .. } = &mut p.observation {
        *actors = vec![person(ANNA), person(BORIS), person(GUARD)];
    }
    p
}
fn theft_scene() -> InhabitantPercept {
    let mut p = frame(SCENE.0, "0/0", "0/0");
    p.day_part = Some(DayPart::Dusk);
    if let PerceptObservation::Visual {
        actors,
        transition,
        actor_cue_index,
        ..
    } = &mut p.observation
    {
        *actors = vec![
            VisualActorCue::observe(BORIS, "тулуп", "средний", 0.41, false),
            person(GUARD),
        ];
        *transition = VisualTransitionKind::CompletedAction {
            predicate: Pred::Take,
            target_kind: BAG,
            instrument_kind: None,
        };
        *actor_cue_index = Some(0);
    }
    p
}
fn says(seq: u32, who: EntityRef, words: &str, contour: IntonationContour) -> InhabitantPercept {
    let mut p = frame(seq, "0/0", "0/0");
    p.day_part = Some(DayPart::Dawn);
    p.observation = PerceptObservation::Speech {
        voice: VoiceCue {
            register: PitchRegister::HighSoprano,
            spectral_brightness: 100,
            direction: RelativeDirection::SameRoom,
            snr_db: 32.0,
        },
        co_visible_actor: Some(VisualActorCue {
            speaking_now: true,
            ..person(who)
        }),
        lattice: synthesize_russian_lattice(words, DialectProfile::MoscowStandard, contour, 32.0),
    };
    p
}
fn asks(words: &str, contour: IntonationContour) -> InhabitantPercept {
    says(2, GUARD, words, contour)
}
fn options() -> T {
    T::FigureAmong {
        occupants: Box::new(leaf(0, CueSelector::Occupants)),
        watches: vec![watch("door", 0, 1), watch("shutter", 0, 1)],
        scene: SCENE,
    }
}
fn who_asked(announcement: T) -> T {
    T::WhoIgnoranceResolve {
        options: Box::new(options()),
        witness: GUARD,
        announcement: Box::new(announcement),
    }
}
fn who_question() -> T {
    leaf(2, CueSelector::IgnoranceAbout(theft(None)))
}
#[test]
fn two_witnesses_identify_the_thief_by_a_morning_question_about_yesterday() {
    // The first guard saw build only. The other guard would have recognized Anna,
    // but cannot tell Boris from a third face. "Who took the bag?"
    let log = [
        roll_call(),
        theft_scene(),
        asks("кто взял суму́", IntonationContour::Ik1Declarative),
    ];
    let e = endowment();
    let disjunction = check_proof(&log, &e, &options()).unwrap();
    assert_eq!(
        disjunction.conclusion,
        F::Or(Box::new(theft(Some(ANNA))), Box::new(theft(Some(BORIS))))
    );
    let possible = check_proof(
        &log,
        &e,
        &T::CoPresentWitnessing {
            scene: SCENE,
            witness: GUARD,
            event: Box::new(options()),
        },
    )
    .unwrap();
    assert_eq!(
        possible.conclusion,
        F::And(
            Box::new(F::CouldKnow(GUARD, Box::new(theft(Some(ANNA))))),
            Box::new(F::CouldKnow(GUARD, Box::new(theft(Some(BORIS)))))
        )
    );
    let proof = who_asked(who_question());
    let j = check_proof(&log, &e, &proof).unwrap();
    assert_eq!(j.conclusion, theft(Some(BORIS)));
    assert!(j.assumptions.contains(&TrustAssumption::Trust(GUARD)));
    assert!(j.assumptions.contains(&TrustAssumption::QuestionTopic(
        PerceptSeq(2),
        SCENE
    )));
    assert_eq!(
        check_proof(&log, &e, &T::Hypothesis(theft(Some(ANNA)))),
        Err(ProofError::OpenHypothesis)
    );
    let mut e_no_view = e.clone();
    e_no_view
        .rooms
        .get_mut(ROOM)
        .unwrap()
        .witness_recognition
        .clear();
    assert!(check_proof(&log, &e_no_view, &proof).is_err());
    // A witness who knows both faces and still asks removes both: the premises
    // are inconsistent, and the checker says so instead of picking a name.
    let mut e_both = e.clone();
    e_both
        .rooms
        .get_mut(ROOM)
        .unwrap()
        .witness_recognition
        .insert(GUARD, [ANNA, BORIS].into());
    assert_eq!(
        check_proof(&log, &e_both, &proof),
        Err(ProofError::InconsistentAssumptions)
    );
}
#[test]
fn a_figure_is_named_only_from_a_counted_and_closed_room() {
    let e = endowment();
    let question = asks("кто взял суму́", IntonationContour::Ik1Declarative);
    // Nobody was counted beforehand: a coat in the dusk names no one.
    let unwatched = T::FigureAmong {
        occupants: Box::new(leaf(0, CueSelector::Occupants)),
        watches: vec![watch("door", 0, 1)],
        scene: SCENE,
    };
    let log = [roll_call(), theft_scene(), question.clone()];
    assert_eq!(
        check_proof(&log, &e, &unwatched),
        Err(ProofError::UnmonitoredIntervalOrPortal)
    );
    // Somebody came in after the count.
    let mut entered = theft_scene();
    if let PerceptObservation::Visual { objects, .. } = &mut entered.observation {
        objects[2].inscription_text = Some("1/0");
    }
    let log = [roll_call(), entered, question.clone()];
    assert_eq!(
        check_proof(&log, &e, &options()),
        Err(ProofError::UnmonitoredIntervalOrPortal)
    );
    // Too dark to see that anything was done at all.
    let mut dark = theft_scene();
    dark.place_cue.light_level = 0.1;
    let log = [roll_call(), dark, question];
    assert_eq!(
        check_proof(&log, &e, &leaf(1, CueSelector::Action)),
        Err(ProofError::CueUnavailable)
    );
    assert!(check_proof(&log, &e, &options()).is_err());
}
#[test]
fn ignorance_about_one_event_says_nothing_about_another() {
    // The guard can say whether Fyodor took the bag; that cannot remove Boris
    // from the room where the chest was opened.
    const FYODOR: &str = "Фёдор";
    let mut e = endowment();
    e.acquaintances.push(AcquaintancePrior {
        name: FYODOR,
        typical_coat: "тулуп",
        stature: "средний",
        voice_register: PitchRegister::Baritone,
    });
    e.rooms
        .get_mut(ROOM)
        .unwrap()
        .witness_recognition
        .insert(GUARD, [ANNA, FYODOR].into());
    let log = [
        roll_call(),
        theft_scene(),
        asks("Фёдор взял суму́", IntonationContour::Ik3PolarQuestion),
    ];
    let would_know = |h: F, about: F| T::ImpliesIntro {
        hypothesis: h,
        body: Box::new(T::CoPresentWitnessing {
            scene: SCENE,
            witness: GUARD,
            event: Box::new(T::Hypothesis(about)),
        }),
    };
    let asked = leaf(2, CueSelector::IgnoranceAbout(theft(Some(FYODOR))));
    let sound = T::IgnoranceAnnouncementElim {
        conditional: Box::new(would_know(theft(Some(FYODOR)), theft(Some(FYODOR)))),
        announcement: Box::new(asked.clone()),
    };
    assert_eq!(
        check_proof(&log, &e, &sound).unwrap().conclusion,
        F::Not(Box::new(theft(Some(FYODOR))))
    );
    let chest = F::Did(Some(BORIS), Pred::Open, BOX, Aspect::Perfective, window());
    // The hypothesis about the chest is never used by the body.
    let unrelated = T::IgnoranceAnnouncementElim {
        conditional: Box::new(T::ImpliesIntro {
            hypothesis: chest.clone(),
            body: Box::new(T::CoPresentWitnessing {
                scene: SCENE,
                witness: GUARD,
                event: Box::new(leaf(1, CueSelector::Action)),
            }),
        }),
        announcement: Box::new(asked.clone()),
    };
    assert_eq!(
        check_proof(&log, &e, &unrelated),
        Err(ProofError::VacuousHypothesis)
    );
    // Using it idly inside a conjunction does not make it the thing she would know.
    let smuggled = T::IgnoranceAnnouncementElim {
        conditional: Box::new(T::ImpliesIntro {
            hypothesis: chest.clone(),
            body: Box::new(T::AndRight(Box::new(T::AndIntro(
                Box::new(T::Hypothesis(chest.clone())),
                Box::new(T::ImpliesIntro {
                    hypothesis: theft(Some(FYODOR)),
                    body: Box::new(T::CoPresentWitnessing {
                        scene: SCENE,
                        witness: GUARD,
                        event: Box::new(T::Hypothesis(theft(Some(FYODOR)))),
                    }),
                }),
            )))),
        }),
        announcement: Box::new(asked),
    };
    assert_eq!(
        check_proof(&log, &e, &smuggled),
        Err(ProofError::MismatchedPremise)
    );
}
#[test]
fn assertion_and_question_about_another_object_do_not_eliminate() {
    for (text, contour) in [
        ("кто откры́л сунду́к", IntonationContour::Ik1Declarative),
        ("Фёдор взял суму́", IntonationContour::Ik1Declarative),
    ] {
        let log = [roll_call(), theft_scene(), asks(text, contour)];
        assert_eq!(
            check_proof(&log, &endowment(), &who_asked(who_question())),
            Err(ProofError::WrongAnnouncement)
        );
    }
}
#[test]
fn an_impersonal_derivation_cannot_authorize_extra_claim_slots() {
    let log = room_log();
    let prop = ClaimProposition {
        subject: None,
        predicate: Pred::Open,
        aspect: Aspect::Perfective,
        object: Some(LexicalEntity::ObjectKind(BOX)),
        instrument: None,
        place: None,
        polarity: true,
    };
    assert!(check_deduced_claim(&log, &endowment(), &endpoint(), &prop).is_ok());
    for bad in [
        ClaimProposition {
            subject: Some(LexicalEntity::PersonName(ANNA)),
            ..prop.clone()
        },
        ClaimProposition {
            place: Some(LexicalEntity::PlaceKind(ROOM)),
            ..prop.clone()
        },
        ClaimProposition {
            object: None,
            ..prop.clone()
        },
        ClaimProposition {
            polarity: false,
            ..prop
        },
    ] {
        assert_eq!(
            check_deduced_claim(&log, &endowment(), &endpoint(), &bad),
            Err(ProofError::MismatchedPremise)
        );
    }
}

#[test]
fn an_explicit_ignorance_reply_uses_the_adjacent_question_and_its_own_speaker() {
    let q = says(2, BORIS, "кто взял суму́", IntonationContour::Ik2WhOrEmphasis);
    let reply = |text| {
        let mut p = says(3, GUARD, text, IntonationContour::Ik1Declarative);
        if let PerceptObservation::Speech { lattice, .. } = &mut p.observation {
            *lattice = synthesize_russian_lattice(
                text,
                DialectProfile::Learner {
                    hard_soft_merge: 0.0,
                    unreduced_o: 0.0,
                    yi_merge: 0.0,
                },
                IntonationContour::Ik1Declarative,
                32.0,
            );
        }
        p
    };
    let proof = who_asked(T::BindIgnoranceReply {
        question: Box::new(who_question()),
        reply: Box::new(leaf(3, CueSelector::IgnoranceWords)),
    });
    let mut log = vec![roll_call(), theft_scene(), q, reply("я ещё не зна́ю, кто")];
    let j = check_proof(&log, &endowment(), &proof).unwrap();
    assert_eq!(j.conclusion, theft(Some(BORIS)));
    assert!(j.assumptions.contains(&TrustAssumption::Trust(GUARD)));
    assert!(!j.assumptions.contains(&TrustAssumption::Trust(BORIS)));
    log[3] = reply("погляди́м");
    assert_eq!(
        check_proof(&log, &endowment(), &proof),
        Err(ProofError::WrongAnnouncement)
    );
}

#[test]
fn a_midpoint_alibi_applies_only_to_a_localized_event() {
    let mut log = room_log();
    if let PerceptObservation::Visual { actors, .. } = &mut log[0].observation {
        actors.push(person(BORIS));
    }
    if let PerceptObservation::Visual {
        actors,
        transition,
        actor_cue_index,
        ..
    } = &mut log[2].observation
    {
        actors[0].recognized_name = None;
        *transition = VisualTransitionKind::CompletedAction {
            predicate: Pred::Open,
            target_kind: BOX,
            instrument_kind: None,
        };
        *actor_cue_index = Some(0);
    }
    let alibi = F::At(BORIS, "лавка", TimeSpan::at(PerceptSeq(2)));
    let conditional = |body| T::ImpliesIntro {
        hypothesis: alibi.clone(),
        body: Box::new(body),
    };
    let mut proof = exclusion(full_watch(), vec![T::Hypothesis(alibi.clone())]);
    assert_eq!(
        check_proof(&log, &endowment(), &conditional(proof.clone())),
        Err(ProofError::MismatchedPremise)
    );
    if let T::SoundRoomExclusion {
        localized_event, ..
    } = &mut proof
    {
        *localized_event = Some(Box::new(leaf(2, CueSelector::Action)));
    }
    let result = check_proof(&log, &endowment(), &conditional(proof)).unwrap();
    assert_eq!(
        result.conclusion,
        F::Implies(
            Box::new(alibi.clone()),
            Box::new(F::Did(
                Some(ANNA),
                Pred::Open,
                BOX,
                Aspect::Perfective,
                TimeSpan::at(PerceptSeq(2))
            ))
        )
    );
    // Seen plainly to be Boris: no amount of exclusion renames him Anna.
    if let PerceptObservation::Visual { actors, .. } = &mut log[2].observation {
        actors[0] = person(BORIS);
    }
    let mut named = exclusion(full_watch(), vec![T::Hypothesis(alibi.clone())]);
    if let T::SoundRoomExclusion {
        localized_event, ..
    } = &mut named
    {
        *localized_event = Some(Box::new(leaf(2, CueSelector::Action)));
    }
    assert_eq!(
        check_proof(&log, &endowment(), &conditional(named)),
        Err(ProofError::MismatchedPremise)
    );
}

#[test]
fn a_register_seen_to_run_backwards_is_not_a_watch() {
    let mut log = room_log();
    log[2] = frame(2, "9/4", "2/1");
    assert_eq!(
        check_proof(&log, &endowment(), &watch("door", 0, 4)),
        Err(ProofError::UnmonitoredIntervalOrPortal)
    );
}

#[test]
fn adjacent_room_surveys_can_share_a_portal_but_cannot_alias_its_counter() {
    let mut e = endowment();
    e.rooms.insert(
        "лавка",
        RoomSurvey {
            landmark: "часы",
            portals: [("door", "door counter")].into(),
            ..RoomSurvey::default()
        },
    );
    let proof = watch("door", 0, 4);
    assert!(check_proof(&room_log(), &e, &proof).is_ok());
    e.rooms
        .get_mut("лавка")
        .unwrap()
        .portals
        .insert("hatch", "door counter");
    assert_eq!(
        check_proof(&room_log(), &e, &proof),
        Err(ProofError::AmbiguousReference)
    );
}
