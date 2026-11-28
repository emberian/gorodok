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
        casts: [
            (
                (Pred::Take, BAG),
                [
                    (ANNA, ("тулуп", "средний")),
                    (BORIS, ("тулуп", "средний")),
                    ("Егор", ("пальто", "высокий")),
                ]
                .into(),
            ),
            ((Pred::Open, BOX), [(ANNA, ("тулуп", "средний"))].into()),
        ]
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
    let elim = T::RoleExclusion {
        exists: Box::new(endpoint()),
        other: BORIS,
    };
    let j = check_proof(&log, &e, &exclusion(full_watch(), vec![elim])).unwrap();
    assert!(j
        .assumptions
        .contains(&TrustAssumption::ExhaustiveCast(Pred::Open, BOX)));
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
fn theft(who: EntityRef) -> F {
    F::Did(
        Some(who),
        Pred::Take,
        BAG,
        Aspect::Perfective,
        TimeSpan::at(PerceptSeq(0)),
    )
}
fn theft_scene() -> InhabitantPercept {
    let mut p = frame(0, "0/0", "0/0");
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
fn asks(words: &str, contour: IntonationContour) -> InhabitantPercept {
    let mut p = frame(1, "0/0", "0/0");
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
            ..person(GUARD)
        }),
        lattice: synthesize_russian_lattice(words, DialectProfile::MoscowStandard, contour, 32.0),
    };
    p
}
fn conditional() -> T {
    T::ImpliesIntro {
        hypothesis: theft(ANNA),
        body: Box::new(T::CoPresentWitnessing {
            scene: PerceptSeq(0),
            witness: GUARD,
            event: Box::new(T::Hypothesis(theft(ANNA))),
        }),
    }
}
fn exclude_anna() -> T {
    T::IgnoranceAnnouncementElim {
        conditional: Box::new(conditional()),
        announcement: Box::new(leaf(1, CueSelector::IgnoranceAbout(theft(ANNA)))),
    }
}
#[test]
fn two_witnesses_identify_the_thief_by_a_morning_question_about_yesterday() {
    // The first guard saw coat and stature only. The other guard would have
    // recognized Anna, but cannot tell Boris from a third face. "Who took the bag?"
    let log = [
        theft_scene(),
        asks("кто взял суму́", IntonationContour::Ik1Declarative),
    ];
    let e = endowment();
    let options = leaf(0, CueSelector::PossibleActors);
    let disjunction = check_proof(&log, &e, &options).unwrap();
    assert_eq!(
        disjunction.conclusion,
        F::Or(Box::new(theft(ANNA)), Box::new(theft(BORIS)))
    );
    let possible = check_proof(
        &log,
        &e,
        &T::CoPresentWitnessing {
            scene: PerceptSeq(0),
            witness: GUARD,
            event: Box::new(options.clone()),
        },
    )
    .unwrap();
    assert_eq!(
        possible.conclusion,
        F::And(
            Box::new(F::CouldKnow(GUARD, Box::new(theft(ANNA)))),
            Box::new(F::CouldKnow(GUARD, Box::new(theft(BORIS))))
        )
    );
    let proof = T::ExcludeAlternative(Box::new(options), Box::new(exclude_anna()));
    let j = check_proof(&log, &e, &proof).unwrap();
    assert_eq!(j.conclusion, theft(BORIS));
    assert!(j.assumptions.contains(&TrustAssumption::Trust(GUARD)));
    assert!(j.assumptions.contains(&TrustAssumption::QuestionTopic(
        PerceptSeq(1),
        PerceptSeq(0)
    )));
    assert_eq!(
        check_proof(&log, &e, &T::Hypothesis(theft(ANNA))),
        Err(ProofError::OpenHypothesis)
    );
    let mut e_no_view = e;
    e_no_view
        .rooms
        .get_mut(ROOM)
        .unwrap()
        .witness_recognition
        .clear();
    assert!(check_proof(&log, &e_no_view, &proof).is_err());
}
#[test]
fn assertion_and_question_about_another_object_do_not_eliminate() {
    for (text, contour) in [
        ("кто откры́л сунду́к", IntonationContour::Ik1Declarative),
        ("Фёдор взял суму́", IntonationContour::Ik1Declarative),
    ] {
        let log = [theft_scene(), asks(text, contour)];
        assert_eq!(
            check_proof(&log, &endowment(), &exclude_anna()),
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
    let mut q = asks("кто взял суму́", IntonationContour::Ik2WhOrEmphasis);
    if let PerceptObservation::Speech {
        co_visible_actor, ..
    } = &mut q.observation
    {
        *co_visible_actor = Some(VisualActorCue {
            speaking_now: true,
            ..person(BORIS)
        });
    }
    let reply = |text| {
        let mut p = asks(text, IntonationContour::Ik1Declarative);
        p.seq = PerceptSeq(2);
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
    let proof = T::IgnoranceAnnouncementElim {
        conditional: Box::new(conditional()),
        announcement: Box::new(T::BindIgnoranceReply {
            question: Box::new(leaf(1, CueSelector::IgnoranceAbout(theft(ANNA)))),
            reply: Box::new(leaf(2, CueSelector::IgnoranceWords)),
        }),
    };
    let mut log = vec![theft_scene(), q, reply("я ещё не зна́ю, кто")];
    let j = check_proof(&log, &endowment(), &proof).unwrap();
    assert_eq!(j.conclusion, F::Not(Box::new(theft(ANNA))));
    assert!(j.assumptions.contains(&TrustAssumption::Trust(GUARD)));
    assert!(!j.assumptions.contains(&TrustAssumption::Trust(BORIS)));
    log[2] = reply("погляди́м");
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
            Box::new(alibi),
            Box::new(F::Did(
                Some(ANNA),
                Pred::Open,
                BOX,
                Aspect::Perfective,
                window()
            ))
        )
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
