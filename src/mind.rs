//! A controller owns its percept prefix. Its only inputs after birth are elapsed local
//! time and new sensory observations. Public routes and work orders supply motor handles.
use crate::epistemic::*;
use crate::ledger::{
    ApertureState, ObligationId, ObligationSpec, PlaceId, PortalId, ResidentId, ThingId,
};
use crate::percept::*;
use crate::phoneme::IntonationContour::*;
use crate::repair::{episode, strongest_admissible_weakening, AdmissibleAlternative};
use crate::russian::*;
use crate::town::*;
use crate::world::{AlterOp, WorldVerb};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionGoal {
    pub kind: QuestionKind,
    pub focus: ClaimProposition,
}

/// A work order supplies the handles needed by the body's custody verbs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub obligation: ObligationId,
    pub courier: ResidentId,
    pub courier_name: &'static str,
    pub item: ThingId,
    pub kind: &'static str,
    pub to: PlaceId,
    pub destination: &'static str,
    pub due_bell: u32,
}

const CHAPEL_LETTER: Delivery = Delivery {
    obligation: OBLIGATION_MARFA_SCROLL,
    courier: RES_MARFA,
    courier_name: "Марфа",
    item: THING_VERSE_SCROLL,
    kind: "письмо",
    to: PLACE_CHASOVNYA,
    destination: "часовня",
    due_bell: 5,
};
const FERRY_MAIL: Delivery = Delivery {
    obligation: OBLIGATION_NIKITA_MAILBAG,
    courier: RES_NIKITA,
    courier_name: "Никита",
    item: THING_SUMA,
    kind: "сума",
    to: PLACE_FERRY,
    destination: "переправа",
    due_bell: 5,
};

/// Policies cannot submit a pre-authorized utterance or a hand-picked proof.
#[derive(Clone, Debug)]
pub enum CandidateIntent {
    Tell {
        claim: ClaimProposition,
        /// The audible question being answered, if any. No episode warrant is required here.
        reply_to: Option<PerceptSeq>,
    },
    Ask(QuestionGoal),
    AnnounceDiscovery(ClaimProposition),
    Recite,
    OfferDelivery(Delivery),
    AcceptDelivery(Delivery),
    FinishDelivery(Delivery),
    Walk(PortalId),
    OpenDoor(PortalId),
    Take(ThingId),
    Deposit(ThingId),
    Inspect(ThingId, Option<ThingId>),
    Alter(ThingId, AlterOp),
}

pub trait CandidatePolicy {
    fn propose(&mut self, view: &ResidentView<'_>, local_step: u64) -> Option<CandidateIntent>;
}

pub struct ResidentView<'a> {
    pub name: &'static str,
    pub log: &'a [InhabitantPercept],
    pub memory: &'a PrivateMemory,
    pub room: &'static str,
    pub in_company: bool,
    pub neighbors: &'a BTreeSet<&'static str>,
    pub topics: &'a [ClaimProposition],
    pub questions: &'a [QuestionGoal],
    pub heard: &'a [Heard],
    pub observed: &'a [(ClaimProposition, PerceptSeq)],
    pub delivery_offered: Option<Delivery>,
    pub recent_discovery: Option<PerceptSeq>,
    pub knows_verse: bool,
}

#[derive(Clone, Debug)]
pub struct Heard {
    pub seq: PerceptSeq,
    pub act: ParsedSpeechAct,
    pub source: Option<&'static str>,
    pub in_room: bool,
}

pub struct ResidentMind<P = DutyPolicy> {
    name: &'static str,
    dialect: DialectProfile,
    policy: P,
    lexicon: RussianLexicon,
    log: Vec<InhabitantPercept>,
    memory: PrivateMemory,
    room: &'static str,
    in_company: bool,
    neighbors: BTreeSet<&'static str>,
    topics: Vec<ClaimProposition>,
    questions: Vec<QuestionGoal>,
    triggers: BTreeMap<(QuestionKind, ClaimProposition), PerceptSeq>,
    observed: Vec<(ClaimProposition, PerceptSeq)>,
    delivery_offered: Option<Delivery>,
    trigger: Option<(PerceptSeq, &'static str)>,
    inscriptions: BTreeMap<&'static str, bool>,
    verse: Option<(PerceptSeq, &'static str)>,
}

impl<P: CandidatePolicy> ResidentMind<P> {
    pub fn new(
        name: &'static str,
        dialect: DialectProfile,
        memory: PrivateMemory,
        policy: P,
    ) -> Self {
        Self {
            name,
            dialect,
            policy,
            lexicon: RussianLexicon::town_default(),
            log: vec![],
            memory,
            room: "",
            in_company: false,
            neighbors: BTreeSet::new(),
            topics: vec![],
            questions: vec![],
            triggers: BTreeMap::new(),
            observed: vec![],
            delivery_offered: None,
            trigger: None,
            inscriptions: BTreeMap::new(),
            verse: None,
        }
    }
    pub fn consumed(&self) -> usize {
        self.log.len()
    }

    fn topic(&mut self, claim: ClaimProposition) {
        if !self.topics.contains(&claim) {
            self.topics.push(claim);
        }
    }
    fn investigate(&mut self, focus: ClaimProposition, kind: QuestionKind, seq: PerceptSeq) {
        self.triggers.insert((kind, focus.clone()), seq);
        let goal = QuestionGoal { focus, kind };
        if !self.questions.contains(&goal) {
            self.questions.push(goal);
        }
    }

    fn perceive(&mut self, p: &InhabitantPercept, heard: &mut Vec<Heard>) {
        if self.room != p.place_cue.archetype {
            self.room = p.place_cue.archetype;
            self.in_company = false;
            self.neighbors.clear();
        }
        if let PerceptObservation::Speech {
            co_visible_actor: Some(face),
            voice,
            ..
        } = &p.observation
        {
            if let Some(name) = face.recognized_name {
                if !self.memory.is_known_resident(name) {
                    self.memory.endowment.acquaintances.push(AcquaintancePrior {
                        name,
                        typical_coat: face.coat,
                        stature: face.stature,
                        voice_register: voice.register,
                    });
                }
            }
        }
        self.memory.ingest(p);
        match &p.observation {
            PerceptObservation::Visual {
                actors,
                objects,
                transition,
                actor_cue_index,
            } => {
                // A scene seen through a door can supply evidence, but only a scene
                // containing oneself (or one's first room glance) establishes company.
                if self.log.is_empty()
                    || actors.iter().any(|a| a.recognized_name == Some(self.name))
                {
                    self.in_company = actors.iter().any(|a| a.recognized_name != Some(self.name));
                    self.neighbors = actors
                        .iter()
                        .filter_map(|a| a.recognized_name)
                        .filter(|n| *n != self.name)
                        .collect();
                }
                if let VisualTransitionKind::CompletedAction {
                    predicate,
                    target_kind,
                    ..
                }
                | VisualTransitionKind::AttemptedOrOngoing {
                    predicate,
                    target_kind,
                } = transition
                {
                    if interesting(*predicate, target_kind) {
                        let name = actor_cue_index
                            .and_then(|i| actors.get(i as usize))
                            .and_then(|a| a.recognized_name);
                        let target = episode(*predicate, target_kind, name);
                        self.observed.push((target.clone(), p.seq));
                        self.topic(target);
                    }
                }
                for o in objects {
                    if let Some(text) = o.inscription_text {
                        let verse = self.inscriptions.entry(text).or_insert_with(|| {
                            synthesize_russian_lattice(text, self.dialect, Ik1Declarative, 26.0)
                                .scan_metre()
                                .best_foot
                                != crate::phoneme::PoeticFoot::Prose
                        });
                        if *verse {
                            self.verse = Some((p.seq, text));
                        }
                    }
                    let compromised = o.apparent_kind == "сума"
                        && self
                            .memory
                            .mirative_discovery_for(o.apparent_kind)
                            .is_some_and(|(_, now)| now == p.seq);
                    let opened = o.mouth_open == Some(true)
                        && self.log.iter().rev().find_map(|q| {
                            if let PerceptObservation::Visual { objects, .. } = &q.observation {
                                objects
                                    .iter()
                                    .find(|old| old.apparent_kind == o.apparent_kind)
                                    .and_then(|old| old.mouth_open)
                            } else {
                                None
                            }
                        }) == Some(false);
                    if compromised || opened {
                        let claim = if compromised {
                            episode(ActionPredicate::BreakSeal, "печать", None)
                        } else {
                            episode(ActionPredicate::Open, o.apparent_kind, None)
                        };
                        self.topic(claim.clone());
                        if !self.observed.iter().any(|(c, _)| {
                            c.predicate == claim.predicate
                                && c.object == claim.object
                                && c.subject.is_some()
                        }) {
                            self.investigate(claim, QuestionKind::Who, p.seq);
                        }
                    }
                }
            }
            PerceptObservation::Speech {
                lattice,
                co_visible_actor,
                voice,
            } => {
                let source = co_visible_actor.as_ref().and_then(|a| a.recognized_name);
                if source == Some(self.name) {
                    return;
                }
                let in_room = voice.direction == RelativeDirection::SameRoom;
                self.in_company |= in_room;
                if let Some(n) = source.filter(|_| in_room) {
                    self.neighbors.insert(n);
                }
                if let Some(h) = self
                    .lexicon
                    .parse_distribution(lattice, 6)
                    .hypotheses
                    .into_iter()
                    .next()
                    .filter(|h| h.posterior >= TAU_HEAR)
                {
                    match &h.act {
                        ParsedSpeechAct::Assert { proposition, .. } => {
                            if let Some(LexicalEntity::ObjectKind(kind)) = proposition.object {
                                if interesting(proposition.predicate, kind) {
                                    self.topic(proposition.clone());
                                    if proposition.subject.is_some() && in_room {
                                        self.investigate(
                                            proposition.clone(),
                                            QuestionKind::HowKnow,
                                            p.seq,
                                        );
                                    }
                                }
                            }
                        }
                        ParsedSpeechAct::Pledge {
                            promisor,
                            object,
                            place,
                            ..
                        } if in_room => {
                            if let Some(order) = [CHAPEL_LETTER, FERRY_MAIL].into_iter().find(|d| {
                                *promisor == Some(self.name)
                                    && self.name == d.courier_name
                                    && *object == Some(LexicalEntity::ObjectKind(d.kind))
                                    && *place == Some(LexicalEntity::PlaceKind(d.destination))
                            }) {
                                self.delivery_offered = Some(order);
                            }
                        }
                        _ => {}
                    }
                    heard.push(Heard {
                        seq: p.seq,
                        act: h.act,
                        source,
                        in_room,
                    });
                }
            }
            _ => {}
        }
    }

    pub fn step(
        &mut self,
        new_percepts: &[InhabitantPercept],
        local_step: u64,
    ) -> Option<WorldVerb> {
        let mut heard = vec![];
        for p in new_percepts {
            assert_eq!(
                p.seq.0 as usize,
                self.log.len(),
                "resident input must extend its own prefix"
            );
            self.perceive(p, &mut heard);
            self.log.push(p.clone());
        }
        let recent_discovery = self
            .memory
            .mirative_discovery_for("сума")
            .map(|(_, seq)| seq);
        let view = ResidentView {
            name: self.name,
            log: &self.log,
            memory: &self.memory,
            room: self.room,
            in_company: self.in_company,
            neighbors: &self.neighbors,
            topics: &self.topics,
            questions: &self.questions,
            observed: &self.observed,
            heard: &heard,
            delivery_offered: self.delivery_offered,
            recent_discovery,
            knows_verse: self.verse.is_some(),
        };
        let intent = self.policy.propose(&view, local_step)?;
        self.trigger = match &intent {
            CandidateIntent::Tell {
                reply_to: Some(seq),
                claim,
            } => heard
                .iter()
                .rev()
                .find(|h| {
                    h.seq == *seq
                        && h.in_room
                        && match &h.act {
                            ParsedSpeechAct::Ask {
                                kind: QuestionKind::HowKnow,
                                ..
                            } => true,
                            ParsedSpeechAct::Ask { focus: Some(q), .. } => {
                                q.predicate == claim.predicate
                                    && q.object == claim.object
                                    && (q.subject.is_none() || q.subject == claim.subject)
                            }
                            _ => false,
                        }
                })
                .map(|h| (h.seq, "answer to question")),
            CandidateIntent::Ask(q) => self
                .triggers
                .get(&(q.kind, q.focus.clone()))
                .map(|&seq| (seq, "question raised by observation"))
                .or_else(|| {
                    self.observed
                        .iter()
                        .rev()
                        .find(|(c, _)| *c == q.focus)
                        .map(|(_, s)| (*s, "check on witnessed act"))
                })
                .or_else(|| {
                    self.triggers
                        .get(&(QuestionKind::HowKnow, q.focus.clone()))
                        .map(|&s| (s, "check on report"))
                }),
            _ => None,
        };
        self.realize(intent)
    }

    pub fn speech_trigger(&self) -> Option<(PerceptSeq, &'static str)> {
        self.trigger
    }

    fn realize(&self, intent: CandidateIntent) -> Option<WorldVerb> {
        use CandidateIntent::*;
        let speech = |act, contour, mode| ProposedUtterance { act, contour, mode };
        let discovery = matches!(intent, AnnounceDiscovery(_));
        let proposal = match intent {
            Tell { claim, .. } | AnnounceDiscovery(claim) => {
                let protected = self.memory.protect_self == Some(self.name)
                    && claim.subject == Some(LexicalEntity::PersonName(self.name))
                    && match claim.object {
                        Some(LexicalEntity::ObjectKind(k)) => interesting(claim.predicate, k),
                        None => matches!(claim.predicate, ActionPredicate::BreakSeal | ActionPredicate::Open | ActionPredicate::Take),
                        _ => false,
                    };
                if protected && self.trigger.is_none() {
                    return None;
                }
                let choices =
                    strongest_admissible_weakening(&self.log, &self.memory, &self.lexicon, &claim);
                let denials = choices.iter().filter(|a| {
                    protected
                        && matches!(a,
                    AdmissibleAlternative::Deliberate { spec, .. } if spec.edit == LieEdit::FlipPolarity
                        && spec.motive == LieMotive::SelfProtection
                        && spec.base_claim.aspect == VerbalAspect::Imperfective)
                });
                for a in denials.chain(choices.iter().filter(|a| {
                    !protected
                        && !matches!(a, AdmissibleAlternative::Deliberate { .. })
                        && (!discovery
                            || matches!(
                                a,
                                AdmissibleAlternative::Honest {
                                    stance: EpistemicStance::Mirative,
                                    ..
                                }
                            ))
                })) {
                    let proposal = a.proposal();
                    let Ok(auth) = EpistemicAuditor::verify_utterance(
                        &self.log,
                        &self.memory,
                        &self.lexicon,
                        self.dialect,
                        &proposal,
                    ) else {
                        continue;
                    };
                    let matches_intent = match (a, auth.primary_act) {
                        (
                            AdmissibleAlternative::Honest {
                                claim,
                                source,
                                stance,
                                ..
                            },
                            Some(ParsedSpeechAct::Assert {
                                proposition,
                                source_kind,
                                stance: s,
                                ..
                            }),
                        ) => *claim == proposition && *source == source_kind && *stance == s,
                        (
                            AdmissibleAlternative::Deliberate { claim, .. },
                            Some(ParsedSpeechAct::Assert { proposition, .. }),
                        ) => *claim == proposition,
                        (AdmissibleAlternative::Evade, Some(ParsedSpeechAct::Evade)) => true,
                        _ => false,
                    };
                    if matches_intent {
                        return Some(if matches!(a, AdmissibleAlternative::Evade) {
                            WorldVerb::Evade {
                                proposal,
                                responding_to: None,
                            }
                        } else {
                            WorldVerb::Assert { proposal }
                        });
                    }
                }
                let proposal = AdmissibleAlternative::Evade.proposal();
                EpistemicAuditor::verify_utterance(
                    &self.log,
                    &self.memory,
                    &self.lexicon,
                    self.dialect,
                    &proposal,
                )
                .ok()?;
                return Some(WorldVerb::Evade {
                    proposal,
                    responding_to: None,
                });
            }
            Ask(goal) => WorldVerb::Ask {
                proposal: speech(
                    SpeechActIntent::Ask {
                        kind: goal.kind,
                        focus: (goal.kind != QuestionKind::HowKnow).then_some(goal.focus),
                    },
                    if goal.kind == QuestionKind::PolarYesNo {
                        Ik3PolarQuestion
                    } else {
                        Ik2WhOrEmphasis
                    },
                    UtteranceMode::NonAssertoric,
                ),
            },
            Recite => {
                let (seq, _) = self.verse?;
                WorldVerb::Recite {
                    proposal: speech(
                        SpeechActIntent::Recite { source_seq: seq },
                        Ik1Declarative,
                        UtteranceMode::Recite,
                    ),
                }
            }
            OfferDelivery(order) => WorldVerb::Pledge {
                obligation_id: order.obligation,
                addressee: order.courier,
                spec: ObligationSpec::CustodyAt {
                    item: order.item,
                    target_place: order.to,
                },
                deadline_bell: order.due_bell,
                proposal: speech(
                    SpeechActIntent::Pledge {
                        promisor: order.courier_name,
                        object: Some(LexicalEntity::ObjectKind(order.kind)),
                        place: Some(LexicalEntity::PlaceKind(order.destination)),
                    },
                    Ik1Declarative,
                    UtteranceMode::NonAssertoric,
                ),
            },
            AcceptDelivery(order) => WorldVerb::Evade {
                responding_to: Some(order.obligation),
                proposal: speech(
                    SpeechActIntent::Accept,
                    Ik1Declarative,
                    UtteranceMode::NonAssertoric,
                ),
            },
            FinishDelivery(order) => {
                return Some(WorldVerb::Fulfill {
                    obligation_id: order.obligation,
                })
            }
            Walk(via) => {
                return Some(WorldVerb::Move {
                    via,
                    complete: true,
                })
            }
            OpenDoor(portal) => {
                return Some(WorldVerb::Alter {
                    target: None,
                    op: AlterOp::SetPortal {
                        portal,
                        aperture: ApertureState::Open,
                        lock_with_key: None,
                    },
                })
            }
            Inspect(target, instrument) => return Some(WorldVerb::Inspect { target, instrument }),
            Take(item) => return Some(WorldVerb::Take { item }),
            Deposit(item) => {
                return Some(WorldVerb::Put {
                    item,
                    into_container: None,
                })
            }
            Alter(target, op) => {
                return Some(WorldVerb::Alter {
                    target: Some(target),
                    op,
                })
            }
        };
        let p = match &proposal {
            WorldVerb::Ask { proposal }
            | WorldVerb::Recite { proposal }
            | WorldVerb::Pledge { proposal, .. }
            | WorldVerb::Evade { proposal, .. } => proposal,
            _ => unreachable!(),
        };
        EpistemicAuditor::verify_utterance(&self.log, &self.memory, &self.lexicon, self.dialect, p)
            .ok()?;
        Some(proposal)
    }
}

fn interesting(predicate: ActionPredicate, kind: &str) -> bool {
    matches!(
        (predicate, kind),
        (ActionPredicate::Open, "сундук")
            | (ActionPredicate::BreakSeal, "печать")
            | (ActionPredicate::Take, "серебро")
    )
}

/// Each shift names a workplace. Everyone navigates the same street map. The
/// timetable never contains a conversation, a witness requirement, or an episode.
struct Routine {
    stations: [&'static str; 5], // night, morning, afternoon, dusk, supper
    dusk_start: u64,
    interest: ActionPredicate,
    // A personal work relationship gives one neighbor priority during overlapping questions.
    answers_first: &'static str,
    check_every: u64,
}
fn routine(id: ResidentId) -> Routine {
    use ActionPredicate::*;
    let office = "контора";
    let hearth = "горница";
    let shop = "лавка";
    let chapel = "часовня";
    let forge = "кузница";
    let ferry = "переправа";
    let yard = "двор";
    let (stations, dusk_start, interest, check_every, answers_first) = match id {
        RES_PYOTR => (
            [office, office, chapel, chapel, hearth],
            31,
            BreakSeal,
            5,
            "Марфа",
        ),
        RES_FYODOR => ([shop, forge, forge, office, hearth], 32, Open, 7, "Самсон"),
        RES_MARFA => (
            [office, office, chapel, office, hearth],
            34,
            BreakSeal,
            3,
            "Пётр",
        ),
        RES_NIKITA => ([shop, office, ferry, ferry, shop], 33, Open, 7, "Лука"),
        RES_SAMSON => ([forge, forge, shop, forge, shop], 30, Open, 6, "Фёдор"),
        RES_KUZMA => ([shop, shop, ferry, shop, hearth], 30, Open, 4, "Никита"),
        RES_ARKHIP => (
            [yard, hearth, chapel, ferry, yard],
            30,
            BreakSeal,
            4,
            "Пётр",
        ),
        RES_SOFYA => (
            [hearth, office, chapel, chapel, hearth],
            31,
            BreakSeal,
            3,
            "Тихон",
        ),
        RES_EREMEI => ([shop, ferry, shop, shop, shop], 32, BreakSeal, 7, "Софья"),
        RES_DUNYA => (
            [hearth, chapel, hearth, hearth, hearth],
            33,
            Open,
            5,
            "Марфа",
        ),
        RES_TIKHON => (
            [chapel, chapel, chapel, chapel, hearth],
            34,
            BreakSeal,
            6,
            "Дуня",
        ),
        _ => ([ferry, ferry, shop, ferry, hearth], 30, Open, 5, "Кузьма"),
    };
    Routine {
        stations,
        dusk_start,
        interest,
        answers_first,
        check_every,
    }
}
fn portal(room: &str) -> Option<PortalId> {
    Some(match room {
        "контора" => PORTAL_KONTORA_DOOR,
        "горница" => PORTAL_HEARTH,
        "лавка" => PORTAL_LAVKA_DOOR,
        "кузница" => PORTAL_KUZNITSA_GATE,
        "часовня" => PORTAL_CHASOVNYA_DOOR,
        "переправа" => PORTAL_FERRY,
        _ => return None,
    })
}

pub struct DutyPolicy {
    id: ResidentId,
    routine: Routine,
    random: u64,
    last_walk: Option<(PortalId, usize)>,
    job_stage: u8,
    delivery_stage: u8,
    spoken: BTreeSet<(u64, &'static str, QuestionKind, ClaimProposition)>,
    answers: BTreeSet<(u64, Option<&'static str>, QuestionKind, ClaimProposition)>,
    last_told: Option<ClaimProposition>,
    performed: Option<u64>,
    announced: Option<PerceptSeq>,
    told: BTreeSet<(u64, &'static str, ClaimProposition)>,
    last_told_step: Option<u64>,
}
impl ResidentMind<DutyPolicy> {
    pub fn berezovka(id: ResidentId, seed: u64) -> Self {
        let prof = berezovka_residents()
            .into_iter()
            .find(|p| p.id == id)
            .expect("Berezovka resident");
        let routine = routine(id);
        let mut mem = PrivateMemory::from_endowment(&[], &prof.endowment);
        mem.endowment.places.extend_from_slice(&routine.stations);
        if id == RES_PYOTR {
            mem.endowment.places
                .extend([CHAPEL_LETTER.destination, FERRY_MAIL.destination]);
        }
        if id == RES_FYODOR {
            mem.protect_self = Some(prof.name);
        }
        Self::new(
            prof.name,
            prof.dialect,
            mem,
            DutyPolicy {
                id,
                routine,
                random: seed ^ u64::from(id.0),
                last_walk: None,
                job_stage: 0,
                delivery_stage: 0,
                spoken: BTreeSet::new(),
                answers: BTreeSet::new(),
                last_told: None,
                performed: None,
                announced: None,
                told: BTreeSet::new(),
                last_told_step: None,
            },
        )
    }
}

impl DutyPolicy {
    fn travel(&mut self, v: &ResidentView<'_>, dest: &str) -> Option<CandidateIntent> {
        let via = portal(if v.room == "двор" { dest } else { v.room })?;
        if let Some((last, cut)) = self.last_walk.take() {
            if last == via
                && v.log[cut..].iter().any(|p| {
                    matches!(
                        p.observation,
                        PerceptObservation::ActionFeedback {
                            outcome: TactileOutcome::Resisted,
                            ..
                        }
                    )
                })
            {
                return Some(CandidateIntent::OpenDoor(via));
            }
        }
        self.last_walk = Some((via, v.log.len()));
        Some(CandidateIntent::Walk(via))
    }

    fn labor(&mut self, v: &ResidentView<'_>, slot: u64) -> Option<CandidateIntent> {
        use CandidateIntent::*;
        // An inspection is a duty, not idle time left over after answering gossip.
        if self.id == RES_SOFYA
            && v.room == "контора"
            && slot % self.routine.check_every == u64::from(self.id.0) % self.routine.check_every
        {
            return Some(Inspect(THING_SUMA, Some(THING_SEAL_LOUPE)));
        }
        if self.id == RES_FYODOR && v.room == "контора" && self.job_stage < 3 {
            // A locksmith who needs cash tests the cashbox first. A resisted latch
            // leads him to the sealed mail instead, then to covering his tracks.
            let seen = |kind| {
                v.log
                    .iter()
                    .rev()
                    .filter(|p| p.place_cue.archetype == v.room)
                    .find_map(|p| match &p.observation {
                        PerceptObservation::Visual { objects, .. } => {
                            Some(objects.iter().any(|o| o.apparent_kind == kind))
                        }
                        _ => None,
                    })
                    .unwrap_or(false)
            };
            let action = match self.job_stage {
                0 if seen("сундук") => Alter(THING_SUNDUK, AlterOp::OpenContainer),
                1 if seen("сума")
                    && v.log.iter().rev().any(|p| {
                        matches!(
                            p.observation,
                            PerceptObservation::ActionFeedback {
                                target_kind: "сундук",
                                outcome: TactileOutcome::Resisted
                            }
                        )
                    }) =>
                {
                    Alter(
                        THING_SUMA,
                        AlterOp::SeparateSeal {
                            new_remnant_id: THING_BROKEN_SEAL_REMNANT,
                        },
                    )
                }
                2 if v.observed.iter().any(|(c, _)| {
                    c.predicate == ActionPredicate::BreakSeal
                        && c.subject == Some(LexicalEntity::PersonName(v.name))
                }) =>
                {
                    Alter(
                        THING_SUMA,
                        AlterOp::ApplySeal {
                            wax_stock: THING_FYODOR_WAX,
                            die: THING_COUNTERFEIT_DIE,
                            wax_units: 2,
                        },
                    )
                }
                _ => return Some(Inspect(THING_SUNDUK, None)),
            };
            self.job_stage += 1;
            return Some(action);
        }
        if self.id == RES_PYOTR && v.room == "контора" && slot >= 12 {
            if let Some(order) = [CHAPEL_LETTER, FERRY_MAIL].get(self.delivery_stage as usize) {
                if v.neighbors.contains(order.courier_name) {
                    self.delivery_stage += 1;
                    return Some(OfferDelivery(*order));
                }
            }
        }
        if let Some(order) = v.delivery_offered {
            let action = match (self.delivery_stage, v.room) {
                (0, "контора") => AcceptDelivery(order),
                // The ferryman's horses take priority over Nikita's promised mail round.
                (1, "контора") if self.id != RES_NIKITA => Take(order.item),
                (2, room) if room == order.destination => Deposit(order.item),
                (3, room) if room == order.destination => FinishDelivery(order),
                _ => return None,
            };
            self.delivery_stage += 1;
            return Some(action);
        }
        None
    }

    fn conversation(&mut self, v: &ResidentView<'_>, step: u64) -> Option<CandidateIntent> {
        use CandidateIntent::*;
        let day = step / 48;
        if self.id == RES_SOFYA
            && v.room == "контора"
            && !v.neighbors.is_empty()
            && self.announced != v.recent_discovery
        {
            self.announced = v.recent_discovery;
            let claim = episode(ActionPredicate::BreakSeal, "печать", None);
            self.last_told = Some(claim.clone());
            self.last_told_step = Some(step);
            return Some(AnnounceDiscovery(claim));
        }
        let mut nearby: Vec<_> = v.heard.iter().rev().filter(|h| h.in_room).collect();
        nearby.sort_by_key(|h| h.source != Some(self.routine.answers_first));
        for heard in nearby {
            if let ParsedSpeechAct::Ask { kind, focus } = &heard.act {
                let target = match kind {
                    QuestionKind::HowKnow if self.last_told_step.is_some_and(|s| step <= s + 1) => {
                        self.last_told.clone()
                    }
                    QuestionKind::HowKnow => None,
                    QuestionKind::Where => focus.clone().map(|mut q| {
                        if let Some(LexicalEntity::PersonName(name)) = q.object {
                            // Only a face heard speaking in this room places the person here.
                            q.place = v.log.iter().rev().find_map(|p| match &p.observation {
                                PerceptObservation::Speech {
                                    voice,
                                    co_visible_actor: Some(face),
                                    ..
                                } if face.recognized_name == Some(name)
                                    && voice.direction == RelativeDirection::SameRoom =>
                                {
                                    Some(LexicalEntity::PlaceKind(p.place_cue.archetype))
                                }
                                _ => None,
                            });
                        }
                        q
                    }),
                    _ => focus.clone(),
                };
                if let Some(mut claim) = target {
                    if claim.subject.is_none() {
                        if let Some(named) = v.topics.iter().rev().find(|t| {
                            t.predicate == claim.predicate
                                && t.object == claim.object
                                && t.subject.is_some()
                        }) {
                            claim = named.clone();
                        }
                    }
                    // Only the named resident answers a polar address in company.
                    if *kind == QuestionKind::PolarYesNo
                        && claim.subject != Some(LexicalEntity::PersonName(v.name))
                    {
                        continue;
                    }
                    if *kind == QuestionKind::Where
                        && claim.place.is_none()
                        && v.neighbors.len() > 1
                    {
                        continue;
                    }
                    if *kind == QuestionKind::Who
                        && !v
                            .topics
                            .iter()
                            .any(|t| t.predicate == claim.predicate && t.object == claim.object)
                        && v.neighbors.len() > 1
                    {
                        continue;
                    }
                    if self
                        .answers
                        .insert((day, heard.source, *kind, claim.clone()))
                    {
                        self.last_told = Some(claim.clone());
                        self.last_told_step = Some(step);
                        return Some(Tell {
                            claim,
                            reply_to: Some(heard.seq),
                        });
                    }
                }
            }
        }
        // A storyteller needs an audience, not a name for every listener.
        if self.id == RES_TIKHON && self.performed != Some(day) && v.knows_verse && v.in_company {
            self.performed = Some(day);
            return Some(Recite);
        }
        if v.neighbors.is_empty() {
            return None;
        }
        if self.id == RES_FYODOR {
            return None;
        }
        // Custodians challenge a participant. Other trades pass news on their rounds;
        // their willingness to speak depends on the quiet interval in their own shift.
        let inquisitive = matches!(self.id, RES_MARFA | RES_SOFYA | RES_PYOTR | RES_ARKHIP);
        if !inquisitive && (step + u64::from(self.id.0)) % (2 + self.routine.check_every % 3) != 0 {
            return None;
        }
        // Prefer cross-examining a named participant when they are in earshot.
        for t in v.topics.iter().rev() {
            if let Some(LexicalEntity::PersonName(n)) = t.subject {
                if inquisitive
                    && t.polarity
                    && v.neighbors.contains(n)
                    && self
                        .spoken
                        .insert((day, v.room, QuestionKind::PolarYesNo, t.clone()))
                {
                    return Some(Ask(QuestionGoal {
                        kind: QuestionKind::PolarYesNo,
                        focus: t.clone(),
                    }));
                }
            }
        }
        for q in v.questions.iter().filter(|q| {
            (q.kind == QuestionKind::Who && inquisitive)
                || self.id == RES_PYOTR
                || self.id == RES_SOFYA
        }) {
            if self.spoken.insert((day, v.room, q.kind, q.focus.clone())) {
                return Some(Ask(q.clone()));
            }
        }
        let mut topics = v.topics.to_vec();
        topics.sort_by_key(|t| (t.subject.is_some(), t.predicate == self.routine.interest));
        for claim in topics.into_iter().rev() {
            if self.told.insert((day, v.room, claim.clone())) {
                self.last_told = Some(claim.clone());
                self.last_told_step = Some(step);
                return Some(Tell {
                    claim,
                    reply_to: None,
                });
            }
        }
        if self.id==RES_PYOTR && self.delivery_stage>=2 && step%48>=24 && !v.neighbors.contains("Никита") && v.log.iter().any(|p|matches!(&p.observation,PerceptObservation::Visual{actors,..} if actors.iter().any(|a|a.recognized_name==Some("Никита")))) {
            let goal=QuestionGoal{kind:QuestionKind::Where,focus:ClaimProposition{object:Some(LexicalEntity::PersonName("Никита")), aspect:VerbalAspect::Imperfective,..episode(ActionPredicate::See,"",None)}};
            if self.spoken.insert((day,v.room,goal.kind,goal.focus.clone())) {return Some(Ask(goal));}
        }
        None
    }
}

impl CandidatePolicy for DutyPolicy {
    fn propose(&mut self, v: &ResidentView<'_>, step: u64) -> Option<CandidateIntent> {
        let slot = step % 48;
        let shift = if slot < 12 || slot >= 44 {
            0
        } else if slot < 24 {
            1
        } else if slot < self.routine.dusk_start {
            2
        } else if slot < 38 {
            3
        } else {
            4
        };
        let dest = self.routine.stations[shift];
        if v.room != dest {
            return self.travel(v, dest);
        }
        if let Some(action) = self.labor(v, slot) {
            return Some(action);
        }
        if (12..44).contains(&slot) {
            if let Some(action) = self.conversation(v, step) {
                return Some(action);
            }
        }
        self.random = self
            .random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        if slot % self.routine.check_every == u64::from(self.id.0) % self.routine.check_every
            || self.last_walk.take().is_some()
        {
            let (item, tool) = match (self.id, v.room) {
                (RES_SOFYA, "контора") => (THING_SUMA, Some(THING_SEAL_LOUPE)),
                (_, "контора") => (
                    if self.random >> 63 == 0 {
                        THING_SUNDUK
                    } else {
                        THING_SUMA
                    },
                    None,
                ),
                (RES_ARKHIP, _) => (THING_LANTERN, None),
                (RES_FYODOR, _) => (THING_LOCKSMITH_FILE, None),
                (_, "часовня") if self.delivery_stage >= 3 || self.id == RES_TIKHON => {
                    (THING_VERSE_SCROLL, None)
                }
                (_, "лавка") => (THING_PROVERB_SLIP, None),
                _ => return None,
            };
            return Some(CandidateIntent::Inspect(item, tool));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::ScheduledInput;

    struct Proposer(ClaimProposition);
    impl CandidatePolicy for Proposer {
        fn propose(&mut self, view: &ResidentView<'_>, _: u64) -> Option<CandidateIntent> {
            Some(CandidateIntent::Tell {
                claim: self.0.clone(),
                reply_to: view.log.last().map(|p| p.seq),
            })
        }
    }

    #[test]
    fn an_external_policy_cannot_turn_an_attempt_into_a_result_or_force_an_unprompted_lie() {
        let mut w = build_berezovka_world();
        let mut mem = PrivateMemory::from_endowment(&[], &w.residents[&RES_NIKITA].endowment);
        mem.protect_self = Some("Никита");
        let claim = episode(ActionPredicate::Open, "сундук", Some("Никита"));
        let mut mind = ResidentMind::new(
            "Никита",
            DialectProfile::MoscowStandard,
            mem,
            Proposer(claim),
        );
        assert!(mind.step(w.visible_percepts(RES_NIKITA), 0).is_none());
        w.commit(ScheduledInput::ResidentAction {
            actor: RES_NIKITA,
            tick_ms: 1,
            verb: WorldVerb::Alter {
                target: Some(THING_SUNDUK),
                op: AlterOp::OpenContainer,
            },
        })
        .unwrap();
        assert!(mind
            .step(&w.visible_percepts(RES_NIKITA)[mind.consumed()..], 1)
            .is_none());
        let q = synthesize_russian_lattice(
            "кто откры́л сунду́к",
            DialectProfile::MoscowStandard,
            Ik2WhOrEmphasis,
            26.,
        );
        w.hear_visitor(
            RES_NIKITA,
            q,
            VoiceCue {
                register: PitchRegister::Baritone,
                spectral_brightness: 120,
                direction: RelativeDirection::SameRoom,
                snr_db: 26.,
            },
        )
        .unwrap();
        let turn = mind
            .step(&w.visible_percepts(RES_NIKITA)[mind.consumed()..], 2)
            .unwrap();
        let proposal = match turn {
            WorldVerb::Assert { proposal } => {
                assert!(matches!(
                    &proposal.mode,
                    UtteranceMode::Lie(LieSpec {
                        edit: LieEdit::FlipPolarity,
                        motive: LieMotive::SelfProtection,
                        anchor: Some(_),
                        ..
                    })
                ));
                proposal
            }
            WorldVerb::Evade { proposal, .. } => proposal,
            other => panic!("unexpected answer {other:?}"),
        };
        w.verify_utterance_for_resident(RES_NIKITA, &proposal)
            .unwrap();
    }
}
