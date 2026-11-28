//! Natural deduction over one resident's local sequence clock and public sensory cues.
//! Proof terms are untrusted. Only leaves read the log. No rule reads a World or seal.
use crate::ledger::DieMarkId;
pub use crate::percept::ResidentEndowment;
use crate::percept::{
    InhabitantPercept, ObjectFacetCue, ObservedSealCue, PerceptObservation, PerceptSeq,
    VisualActorCue, VisualTransitionKind, FACE_RECOGNITION_CLARITY_MIN, INSCRIPTION_READ_LIGHT_MIN,
    LOUPE_SEAL_LIGHT_MIN,
};
pub use crate::russian::{ActionPredicate as Pred, VerbalAspect as Aspect};
use crate::russian::{
    ClaimProposition, LexicalEntity, ParsedSpeechAct, QuestionKind, RussianLexicon,
};
use std::collections::{BTreeMap, BTreeSet};

pub type EntityRef = &'static str;
pub type ResidentRef = EntityRef;
pub type PlaceRef = &'static str;
pub type ObjRef = &'static str;
pub type PortalRef = &'static str;

#[derive(borsh::BorshSerialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeSpan {
    pub start: PerceptSeq,
    pub end: PerceptSeq,
}
impl TimeSpan {
    pub fn at(t: PerceptSeq) -> Self {
        Self { start: t, end: t }
    }
    fn covers(self, t: Self) -> bool {
        self.start <= t.start && t.end <= self.end
    }
}

#[derive(borsh::BorshSerialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct WatchCounts {
    pub entries: u16,
    pub exits: u16,
}

#[derive(borsh::BorshSerialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FacetAtom {
    MouthOpen(bool),
    Sealed(bool),
    ResolvedMark(DieMarkId),
    CordNicked(bool),
    Inscription(&'static str),
}

#[derive(borsh::BorshSerialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EpistemicFormula {
    At(EntityRef, PlaceRef, TimeSpan),
    ObjFacet(ObjRef, FacetAtom, TimeSpan),
    Did(Option<EntityRef>, Pred, ObjRef, Aspect, TimeSpan),
    PortalReading(PortalRef, u64, u64, PerceptSeq),
    PortalWatched(PortalRef, TimeSpan, WatchCounts),
    RoomOccupants(PlaceRef, BTreeSet<EntityRef>, TimeSpan),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    Not(Box<Self>),
    Implies(Box<Self>, Box<Self>),
    ExistsActor(Pred, ObjRef, TimeSpan),
    /// A scar/remnant dates the observation, not the breaking. It cannot localize a culprit.
    PriorSealBreak(ObjRef, PerceptSeq),
    Knows(ResidentRef, Box<Self>),
    CouldKnow(ResidentRef, Box<Self>),
    HeardIgnoranceWords(ResidentRef, PerceptSeq),
    AnnouncedIgnorance(ResidentRef, Box<Self>, PerceptSeq),
}
use EpistemicFormula as F;

/// Surveyed single-room view. A unique fixed landmark in the image identifies
/// the source room even when the observer is looking through a doorway.
/// Each portal has a distinct, continuously running, non-resetting pair of counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomSurvey {
    pub landmark: ObjRef,
    pub portals: BTreeMap<PortalRef, ObjRef>,
    /// Unique, fixed objects operated only from this room.
    pub fixtures: BTreeSet<ObjRef>,
    /// Residents with an attentive, unobstructed view of the event in bright light,
    /// and whose faces they can distinguish in that view.
    pub witness_recognition: BTreeMap<ResidentRef, BTreeSet<EntityRef>>,
}

/// Light below which a figure's outline and what it is doing cannot be made out.
pub const SILHOUETTE_LIGHT_MIN: f32 = 0.15;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrustAssumption {
    Survey(PlaceRef),
    ContinuousRegister(PortalRef),
    SharedView(ResidentRef, PerceptSeq),
    /// Acoustic interpretation and conversational reference to this prior event.
    QuestionTopic(PerceptSeq, PerceptSeq),
    /// Sincere, information-seeking speaker remembering the witnessed event.
    Trust(ResidentRef),
}
pub type Assumptions = BTreeSet<TrustAssumption>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgement {
    pub conclusion: F,
    pub assumptions: Assumptions,
    /// Largest sequence read by this derivation, including discharged subproofs.
    pub latest: Option<PerceptSeq>,
    /// Hypotheses this derivation actually rests on and has not yet discharged.
    pub open: BTreeSet<F>,
}
impl Judgement {
    fn new(conclusion: F) -> Self {
        Self {
            conclusion,
            assumptions: BTreeSet::new(),
            latest: None,
            open: BTreeSet::new(),
        }
    }
    fn use_premise(&mut self, other: &Self) {
        self.assumptions.extend(other.assumptions.iter().cloned());
        self.open.extend(other.open.iter().cloned());
        self.latest = self.latest.max(other.latest);
    }
}

#[derive(borsh::BorshSerialize, Clone, Debug, PartialEq, Eq)]
pub enum CueSelector {
    Facet(ObjRef, FacetAtom),
    BrokenSealTrace(ObjRef),
    Presence(EntityRef),
    Action,
    Occupants,
    Counter(PortalRef),
    /// The question must identify this exact earlier action. `Did(Some(x), ..)` is
    /// matched only by a yes/no question that names x; `Did(None, ..)` only by "who".
    IgnoranceAbout(F),
    IgnoranceWords,
}

#[derive(borsh::BorshSerialize, Clone, Debug, PartialEq, Eq)]
pub enum ProofTerm {
    PerceptLeaf(PerceptSeq, CueSelector),
    Hypothesis(F),
    ImpliesIntro {
        hypothesis: F,
        body: Box<Self>,
    },
    AndIntro(Box<Self>, Box<Self>),
    AndLeft(Box<Self>),
    AndRight(Box<Self>),
    /// From A or B and not A (respectively not B), infer the other disjunct.
    ExcludeAlternative(Box<Self>, Box<Self>),
    EndpointStateChange {
        closed_proof: Box<Self>,
        open_proof: Box<Self>,
    },
    CounterDelta {
        before: Box<Self>,
        after: Box<Self>,
    },
    SoundRoomExclusion {
        exists: Box<Self>,
        occupants: Box<Self>,
        /// A completed event localized within the window permits alibis at that instant.
        localized_event: Option<Box<Self>>,
        suspect: EntityRef,
        watches: Vec<Self>,
        eliminations: Vec<Self>,
    },
    /// An unrecognized figure seen acting at `scene` is one of the people counted in
    /// the room earlier, provided nobody entered since. Names come from percepts and
    /// the conservation of bodies, never from a list of who is supposed to exist.
    FigureAmong {
        occupants: Box<Self>,
        watches: Vec<Self>,
        scene: PerceptSeq,
    },
    /// A witness with a clear view asked who did it. Every candidate that witness
    /// would have recognized is removed at once; exactly one must remain.
    WhoIgnoranceResolve {
        options: Box<Self>,
        witness: ResidentRef,
        announcement: Box<Self>,
    },
    CoPresentWitnessing {
        scene: PerceptSeq,
        witness: ResidentRef,
        event: Box<Self>,
    },
    BindIgnoranceReply {
        question: Box<Self>,
        reply: Box<Self>,
    },
    IgnoranceAnnouncementElim {
        conditional: Box<Self>,
        announcement: Box<Self>,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ProofError {
    MissingPercept,
    CueUnavailable,
    AmbiguousReference,
    MismatchedPremise,
    OpenHypothesis,
    UnmonitoredIntervalOrPortal,
    UneliminatedCandidate,
    WrongAnnouncement,
    /// An implication whose body never uses its hypothesis proves nothing about it.
    VacuousHypothesis,
    /// The premises rule out every candidate: some trust assumption is false.
    InconsistentAssumptions,
}
use ProofError as E;
type Result<T> = std::result::Result<T, ProofError>;

struct Checker<'a> {
    log: &'a [InhabitantPercept],
    endowment: &'a ResidentEndowment,
}

fn unique<T>(mut it: impl Iterator<Item = T>) -> Result<T> {
    let first = it.next().ok_or(E::CueUnavailable)?;
    if it.next().is_some() {
        Err(E::AmbiguousReference)
    } else {
        Ok(first)
    }
}

fn action(p: &InhabitantPercept) -> Result<(Pred, ObjRef, Aspect, &VisualActorCue)> {
    let PerceptObservation::Visual {
        actors,
        transition,
        actor_cue_index: Some(index),
        ..
    } = &p.observation
    else {
        return Err(E::CueUnavailable);
    };
    let (pred, obj, aspect) = match transition {
        VisualTransitionKind::CompletedAction {
            predicate,
            target_kind,
            ..
        } => (*predicate, *target_kind, Aspect::Perfective),
        VisualTransitionKind::AttemptedOrOngoing {
            predicate,
            target_kind,
        } => (*predicate, *target_kind, Aspect::Imperfective),
        _ => return Err(E::CueUnavailable),
    };
    Ok((
        pred,
        obj,
        aspect,
        actors.get(*index as usize).ok_or(E::CueUnavailable)?,
    ))
}

fn objects(p: &InhabitantPercept) -> Result<&[ObjectFacetCue]> {
    match &p.observation {
        PerceptObservation::Visual { objects, .. } => Ok(objects),
        _ => Err(E::CueUnavailable),
    }
}

fn facet_seen(cue: &ObjectFacetCue, facet: &FacetAtom, light: f32) -> bool {
    match facet {
        FacetAtom::MouthOpen(b) => light >= 0.15 && cue.mouth_open == Some(*b),
        FacetAtom::Sealed(b) => {
            light >= 0.20
                && cue
                    .seal
                    .is_some_and(|s| matches!(s, ObservedSealCue::IntactWax { .. }) == *b)
        }
        // Resolution was already redacted by the optical/loupe projection.
        FacetAtom::ResolvedMark(m) => {
            light >= LOUPE_SEAL_LIGHT_MIN
                && (matches!(cue.seal, Some(ObservedSealCue::IntactWax { resolved_mark: Some(id) }) if id == *m)
                    || cue.broken_remnant_mark == Some(Some(*m)))
        }
        FacetAtom::CordNicked(b) => light >= LOUPE_SEAL_LIGHT_MIN && cue.cord_nicked == Some(*b),
        FacetAtom::Inscription(s) => {
            light >= INSCRIPTION_READ_LIGHT_MIN && cue.inscription_text == Some(*s)
        }
    }
}

fn alternatives(mut facts: impl DoubleEndedIterator<Item = F>) -> Result<F> {
    let last = facts.next_back().ok_or(E::CueUnavailable)?;
    Ok(facts.rfold(last, |rest, f| F::Or(Box::new(f), Box::new(rest))))
}

impl<'a> Checker<'a> {
    fn named(&self, a: &VisualActorCue) -> Option<EntityRef> {
        a.recognized_name.filter(|name| {
            a.face_clarity >= FACE_RECOGNITION_CLARITY_MIN
                && self.endowment.acquaintances.iter().any(|p| p.name == *name)
        })
    }

    fn at(&self, seq: PerceptSeq) -> Result<&'a InhabitantPercept> {
        self.log
            .get(seq.0 as usize)
            .filter(|p| p.seq == seq)
            .ok_or(E::MissingPercept)
    }

    fn room(&self, p: &InhabitantPercept) -> Result<(PlaceRef, &RoomSurvey)> {
        let cues = objects(p)?;
        let (name, room) = unique(
            self.endowment
                .rooms
                .iter()
                .filter(|(_, room)| cues.iter().any(|o| o.apparent_kind == room.landmark)),
        )?;
        unique(cues.iter().filter(|o| o.apparent_kind == room.landmark))?;
        Ok((*name, room))
    }

    /// Both readings must be of one plaque seen from one room, and no reading the
    /// resident took in between may run backwards: a reset that was seen is not a watch.
    fn register_ran_on(&self, portal: PortalRef, from: PerceptSeq, to: PerceptSeq) -> Result<()> {
        let (room, survey) = self.room(self.at(from)?)?;
        if self.room(self.at(to)?)?.0 != room {
            return Err(E::MismatchedPremise);
        }
        let display = survey.portals.get(portal).ok_or(E::CueUnavailable)?;
        let mut last = (0u64, 0u64);
        for seq in from.0..=to.0 {
            let p = self.at(PerceptSeq(seq))?;
            let Ok(cues) = objects(p) else { continue };
            if self.room(p).map(|r| r.0) != Ok(room)
                || !(p.place_cue.light_level >= INSCRIPTION_READ_LIGHT_MIN)
            {
                continue;
            }
            for face in cues.iter().filter(|o| o.apparent_kind == *display) {
                let Some((a, b)) = face.inscription_text.and_then(|s| s.split_once('/')) else {
                    continue;
                };
                let (Ok(a), Ok(b)) = (a.parse::<u64>(), b.parse::<u64>()) else {
                    continue;
                };
                if a < last.0 || b < last.1 {
                    return Err(E::UnmonitoredIntervalOrPortal);
                }
                last = (a, b);
            }
        }
        Ok(())
    }

    fn fixture_room(&self, obj: ObjRef) -> Result<(PlaceRef, &RoomSurvey)> {
        let (name, survey) = unique(
            self.endowment
                .rooms
                .iter()
                .filter(|(_, s)| s.fixtures.contains(obj)),
        )?;
        Ok((*name, survey))
    }

    fn speech<'p>(
        &self,
        p: &'p InhabitantPercept,
    ) -> Result<(ResidentRef, &'p crate::phoneme::PhonemeLattice)> {
        let PerceptObservation::Speech {
            co_visible_actor: Some(actor),
            lattice,
            ..
        } = &p.observation
        else {
            return Err(E::WrongAnnouncement);
        };
        let speaker = self
            .named(actor)
            .filter(|_| actor.speaking_now)
            .ok_or(E::WrongAnnouncement)?;
        lattice.validate().map_err(|_| E::WrongAnnouncement)?;
        Ok((speaker, lattice))
    }

    fn leaf(&self, seq: PerceptSeq, cue: &CueSelector) -> Result<Judgement> {
        let p = self.at(seq)?;
        let t = TimeSpan::at(seq);
        let light = p.place_cue.light_level;
        let mut assumptions = Assumptions::new();
        let conclusion = match cue {
            CueSelector::BrokenSealTrace(obj) => {
                let o = unique(objects(p)?.iter().filter(|o| o.apparent_kind == *obj))?;
                let scar = o.mouth_open.is_some() && facet_seen(o, &FacetAtom::CordNicked(true), light);
                if !scar && !(light >= 0.20 && o.broken_remnant_mark.is_some()) {
                    return Err(E::CueUnavailable);
                }
                F::PriorSealBreak(obj, seq)
            }
            CueSelector::Facet(obj, facet) => {
                let o = unique(objects(p)?.iter().filter(|o| o.apparent_kind == *obj))?;
                if !facet_seen(o, facet, light) {
                    return Err(E::CueUnavailable);
                }
                F::ObjFacet(obj, facet.clone(), t)
            }
            CueSelector::Action => {
                let (pred, obj, aspect, actor) = action(p)?;
                if !(light >= SILHOUETTE_LIGHT_MIN) {
                    return Err(E::CueUnavailable);
                }
                F::Did(self.named(actor), pred, obj, aspect, t)
            }
            CueSelector::Presence(_) | CueSelector::Occupants => {
                let (room, _) = self.room(p)?;
                assumptions.insert(TrustAssumption::Survey(room));
                let PerceptObservation::Visual { actors, .. } = &p.observation else {
                    return Err(E::CueUnavailable);
                };
                if let CueSelector::Presence(name) = cue {
                    if !actors.iter().any(|a| self.named(a) == Some(*name)) {
                        return Err(E::CueUnavailable);
                    }
                    F::At(name, room, t)
                } else {
                    if !(light >= FACE_RECOGNITION_CLARITY_MIN) {
                        return Err(E::CueUnavailable);
                    }
                    let names: BTreeSet<_> = actors
                        .iter()
                        .map(|a| self.named(a))
                        .collect::<Option<_>>()
                        .ok_or(E::CueUnavailable)?;
                    if names.len() != actors.len() {
                        return Err(E::AmbiguousReference);
                    }
                    F::RoomOccupants(room, names, t)
                }
            }
            CueSelector::Counter(portal) => {
                let (room, survey) = self.room(p)?;
                let display = survey.portals.get(portal).ok_or(E::CueUnavailable)?;
                // Adjacent room surveys may list the same physical portal. Its
                // fixed register must resolve to the same pair of labels in each.
                if self
                    .endowment
                    .rooms
                    .values()
                    .flat_map(|r| &r.portals)
                    .any(|(id, label)| (id == portal) != (label == display))
                {
                    return Err(E::AmbiguousReference);
                }
                let face = unique(objects(p)?.iter().filter(|o| o.apparent_kind == *display))?;
                if !(light >= INSCRIPTION_READ_LIGHT_MIN) {
                    return Err(E::CueUnavailable);
                }
                let (ins, outs) = face
                    .inscription_text
                    .and_then(|s| s.split_once('/'))
                    .ok_or(E::CueUnavailable)?;
                assumptions.insert(TrustAssumption::Survey(room));
                assumptions.insert(TrustAssumption::ContinuousRegister(portal));
                F::PortalReading(
                    portal,
                    ins.parse().map_err(|_| E::CueUnavailable)?,
                    outs.parse().map_err(|_| E::CueUnavailable)?,
                    seq,
                )
            }
            CueSelector::IgnoranceWords => {
                use crate::russian::{transcribe_russian, DialectProfile};
                let (speaker, lattice) = self.speech(p)?;
                // Evade conflates "I don't know" with "we'll see". Require a specific
                // pronunciation with enough unconditional mass to exclude a competing citation.
                let (score, path) = lattice.viterbi_best_path().ok_or(E::WrongAnnouncement)?;
                let log_total = lattice.forward_scores()[lattice.nodes.len() - 1];
                let mass = (score - log_total).exp() * lattice.retained_mass;
                let phones: Vec<_> = path
                    .iter()
                    .map(|arc| arc.phone)
                    .filter(|p| !p.is_boundary())
                    .collect();
                let words_match = ["не зна́ю", "я ещё не зна́ю, кто"].iter().any(|text| {
                    DialectProfile::STANDARD_VARIANTS.iter().any(|d| {
                        transcribe_russian(text, *d)
                            .iter()
                            .map(|s| s.primary)
                            .eq(phones.iter().copied())
                    })
                });
                if !words_match
                    || !crate::hearing::citable(mass, lattice)
                    || lattice.scan_metre().intonation
                        == crate::phoneme::IntonationContour::Ik3PolarQuestion
                {
                    return Err(E::WrongAnnouncement);
                }
                F::HeardIgnoranceWords(speaker, seq)
            }
            CueSelector::IgnoranceAbout(f) => {
                let F::Did(name, pred, obj, aspect, span) = f else {
                    return Err(E::WrongAnnouncement);
                };
                if *span != TimeSpan::at(span.start) || span.end >= seq {
                    return Err(E::WrongAnnouncement);
                }
                let (op, target, seen_aspect, _) = action(self.at(span.start)?)?;
                if (op, target, seen_aspect) != (*pred, *obj, *aspect) {
                    return Err(E::WrongAnnouncement);
                }
                let (speaker, lattice) = self.speech(p)?;
                let dist = RussianLexicon::town_default().parse_distribution(lattice, 6);
                let matches = |act: &ParsedSpeechAct| {
                    let ParsedSpeechAct::Ask {
                        kind,
                        focus: Some(prop),
                    } = act
                    else {
                        return false;
                    };
                    let subject = match (kind, name) {
                        (QuestionKind::PolarYesNo, Some(name)) => {
                            Some(LexicalEntity::PersonName(name))
                        }
                        (QuestionKind::Who, None) => None,
                        _ => return false,
                    };
                    prop == &ClaimProposition {
                        subject,
                        predicate: *pred,
                        aspect: *aspect,
                        object: Some(LexicalEntity::ObjectKind(obj)),
                        place: None,
                        instrument: None,
                        polarity: true,
                    }
                };
                // Binding a topic to an unresolved or merely best-guess question
                // cannot discharge a branch. Require a majority and unanimity of citable acts.
                let posterior: f32 = dist
                    .hypotheses
                    .iter()
                    .filter(|h| matches(&h.act))
                    .map(|h| h.posterior)
                    .sum();
                if !(posterior > 0.5)
                    || dist
                        .hypotheses
                        .iter()
                        .any(|h| crate::hearing::citable(h.posterior, lattice) && !matches(&h.act))
                {
                    return Err(E::WrongAnnouncement);
                }
                assumptions.insert(TrustAssumption::QuestionTopic(seq, span.start));
                F::AnnouncedIgnorance(speaker, Box::new(f.clone()), seq)
            }
        };
        Ok(Judgement {
            conclusion,
            assumptions,
            latest: Some(seq),
            open: BTreeSet::new(),
        })
    }

    fn check(&self, term: &ProofTerm, context: &mut Vec<F>) -> Result<Judgement> {
        use ProofTerm::*;
        match term {
            PerceptLeaf(s, cue) => self.leaf(*s, cue),
            Hypothesis(f) => {
                if !context.contains(f) {
                    return Err(E::OpenHypothesis);
                }
                let mut j = Judgement::new(f.clone());
                j.open.insert(f.clone());
                Ok(j)
            }
            ImpliesIntro { hypothesis, body } => {
                context.push(hypothesis.clone());
                let result = self.check(body, context);
                context.pop();
                let mut j = result?;
                if !j.open.remove(hypothesis) {
                    return Err(E::VacuousHypothesis);
                }
                j.conclusion = F::Implies(Box::new(hypothesis.clone()), Box::new(j.conclusion));
                Ok(j)
            }
            AndLeft(pair) | AndRight(pair) => {
                let mut j = self.check(pair, context)?;
                let F::And(l, r) = j.conclusion else {
                    return Err(E::MismatchedPremise);
                };
                j.conclusion = if matches!(term, AndLeft(_)) { *l } else { *r };
                Ok(j)
            }
            AndIntro(a, b)
            | BindIgnoranceReply {
                question: a,
                reply: b,
            }
            | ExcludeAlternative(a, b)
            | CounterDelta {
                before: a,
                after: b,
            }
            | EndpointStateChange {
                closed_proof: a,
                open_proof: b,
            }
            | IgnoranceAnnouncementElim {
                conditional: a,
                announcement: b,
            } => {
                let mut first = self.check(a, context)?;
                let second = self.check(b, context)?;
                let result = match (term, &first.conclusion, &second.conclusion) {
                    (
                        BindIgnoranceReply { .. },
                        F::AnnouncedIgnorance(_, phi, q),
                        F::HeardIgnoranceWords(speaker, r),
                    ) if q.0.checked_add(1) == Some(r.0) => {
                        first
                            .assumptions
                            .insert(TrustAssumption::QuestionTopic(*r, *q));
                        F::AnnouncedIgnorance(speaker, phi.clone(), *r)
                    }
                    (AndIntro(..), a, b) => F::And(Box::new(a.clone()), Box::new(b.clone())),
                    (ExcludeAlternative(..), F::Or(a, b), F::Not(no)) if a == no => *b.clone(),
                    (ExcludeAlternative(..), F::Or(a, b), F::Not(no)) if b == no => *a.clone(),
                    (
                        CounterDelta { .. },
                        F::PortalReading(p, a, b, t),
                        F::PortalReading(q, c, d, u),
                    ) if p == q && t < u => {
                        self.register_ran_on(p, *t, *u)?;
                        let delta = |x: u64, y: u64| {
                            y.checked_sub(x)
                                .and_then(|v| u16::try_from(v).ok())
                                .ok_or(E::MismatchedPremise)
                        };
                        F::PortalWatched(
                            p,
                            TimeSpan { start: *t, end: *u },
                            WatchCounts {
                                entries: delta(*a, *c)?,
                                exits: delta(*b, *d)?,
                            },
                        )
                    }
                    (
                        EndpointStateChange { .. },
                        F::ObjFacet(x, closed, t),
                        F::ObjFacet(y, open, u),
                    ) if x == y && t.start == t.end && u.start == u.end && t.end < u.start => {
                        let (room, _) = self.fixture_room(x)?;
                        if self.room(self.at(t.start)?)?.0 != room
                            || self.room(self.at(u.end)?)?.0 != room
                        {
                            return Err(E::MismatchedPremise);
                        }
                        first.assumptions.insert(TrustAssumption::Survey(room));
                        let pred = match (closed, open) {
                            (FacetAtom::MouthOpen(false), FacetAtom::MouthOpen(true)) => Pred::Open,
                            (FacetAtom::Sealed(true), FacetAtom::Sealed(false)) => Pred::BreakSeal,
                            (FacetAtom::ResolvedMark(a), FacetAtom::ResolvedMark(b)) if a != b
                                && [t.start, u.end].into_iter().all(|s| self.at(s).ok()
                                    .and_then(|p| objects(p).ok()).is_some_and(|cues| cues.iter().any(|o|
                                        o.apparent_kind == *x && o.mouth_open.is_some()
                                        && matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }))))) => Pred::BreakSeal,
                            _ => return Err(E::MismatchedPremise),
                        };
                        F::ExistsActor(
                            pred,
                            x,
                            TimeSpan {
                                start: t.end,
                                end: u.start,
                            },
                        )
                    }
                    (
                        IgnoranceAnnouncementElim { .. },
                        F::Implies(h, k),
                        F::AnnouncedIgnorance(b, psi, t),
                    ) if matches!(k.as_ref(), F::Knows(a,phi) if a == b && phi == psi && phi == h)
                        && matches!(h.as_ref(), F::Did(Some(_), ..))
                        && first.latest.is_none_or(|s| s < *t) =>
                    {
                        first.assumptions.insert(TrustAssumption::Trust(b));
                        F::Not(h.clone())
                    }
                    _ => return Err(E::MismatchedPremise),
                };
                first.use_premise(&second);
                first.conclusion = result;
                Ok(first)
            }
            SoundRoomExclusion {
                exists,
                occupants,
                localized_event,
                suspect,
                watches,
                eliminations,
            } => {
                let mut j = self.check(exists, context)?;
                let start = self.check(occupants, context)?;
                let F::ExistsActor(pred, obj, span) = j.conclusion else {
                    return Err(E::MismatchedPremise);
                };
                let F::RoomOccupants(room, ref candidates, when) = start.conclusion else {
                    return Err(E::UnmonitoredIntervalOrPortal);
                };
                let (site, survey) = self.fixture_room(obj)?;
                if site != room
                    || when != TimeSpan::at(span.start)
                    || span.start >= span.end
                    || !candidates.contains(suspect)
                {
                    return Err(E::MismatchedPremise);
                }
                j.use_premise(&start);
                j.assumptions.insert(TrustAssumption::Survey(room));
                let mut coverage: BTreeMap<PortalRef, Vec<TimeSpan>> = BTreeMap::new();
                for watch in watches {
                    let w = self.check(watch, context)?;
                    match w.conclusion {
                        F::PortalWatched(
                            id,
                            t,
                            WatchCounts {
                                entries: 0,
                                exits: 0,
                            },
                        ) if t.start < t.end => {
                            coverage.entry(id).or_default().push(t);
                        }
                        _ => return Err(E::UnmonitoredIntervalOrPortal),
                    }
                    j.use_premise(&w);
                }
                if survey.portals.is_empty() {
                    return Err(E::UnmonitoredIntervalOrPortal);
                }
                for portal in survey.portals.keys() {
                    let spans = coverage
                        .get_mut(portal)
                        .ok_or(E::UnmonitoredIntervalOrPortal)?;
                    spans.sort_unstable();
                    let mut through = span.start;
                    for t in spans {
                        if t.start > through {
                            break;
                        }
                        through = through.max(t.end);
                    }
                    if through < span.end {
                        return Err(E::UnmonitoredIntervalOrPortal);
                    }
                }
                // All alibis must exclude the SAME event. Different instants could
                // describe different operations on the same object.
                let mut event_time = span;
                if let Some(proof) = localized_event {
                    let event = self.check(proof, context)?;
                    let F::Did(seen, p, o, Aspect::Perfective, t) = event.conclusion else {
                        return Err(E::MismatchedPremise);
                    };
                    // A recognized actor is that person; exclusion cannot rename them.
                    if seen.is_some_and(|who| who != *suspect) || (p, o) != (pred, obj)
                        || t != TimeSpan::at(t.start)
                        || !span.covers(t)
                        || self.room(self.at(t.start)?)?.0 != room
                    {
                        return Err(E::MismatchedPremise);
                    }
                    event_time = t;
                    j.use_premise(&event);
                }
                let mut remaining = candidates.clone();
                remaining.remove(suspect);
                for term in eliminations {
                    let e = self.check(term, context)?;
                    let other = match &e.conclusion {
                        F::Not(no) => match **no {
                            F::Did(Some(other), p, o, Aspect::Perfective, t)
                                if (p, o, t) == (pred, obj, event_time) =>
                            {
                                other
                            }
                            _ => return Err(E::MismatchedPremise),
                        },
                        // A point away cannot exclude an event at an unknown time in a window.
                        F::At(other, away, t) if *away != room && t.covers(event_time) => *other,
                        _ => return Err(E::MismatchedPremise),
                    };
                    if !remaining.remove(other) {
                        return Err(E::MismatchedPremise);
                    }
                    j.use_premise(&e);
                }
                if !remaining.is_empty() {
                    return Err(E::UneliminatedCandidate);
                }
                j.conclusion = F::Did(Some(suspect), pred, obj, Aspect::Perfective, event_time);
                Ok(j)
            }
            FigureAmong {
                occupants,
                watches,
                scene,
            } => {
                let mut j = self.check(occupants, context)?;
                let (room, present, when) = match &j.conclusion {
                    F::RoomOccupants(room, present, when) => (*room, present.clone(), *when),
                    _ => return Err(E::MismatchedPremise),
                };
                let p = self.at(*scene)?;
                let (pred, obj, aspect, figure) = action(p)?;
                let (seen_room, survey) = self.room(p)?;
                if seen_room != room
                    || when != TimeSpan::at(when.start)
                    || when.start >= *scene
                    || !(p.place_cue.light_level >= SILHOUETTE_LIGHT_MIN)
                {
                    return Err(E::MismatchedPremise);
                }
                // Nobody may have come in between the count and the scene.
                let mut coverage: BTreeMap<PortalRef, Vec<TimeSpan>> = BTreeMap::new();
                for watch in watches {
                    let w = self.check(watch, context)?;
                    match w.conclusion {
                        F::PortalWatched(id, t, WatchCounts { entries: 0, .. })
                            if t.start < t.end =>
                        {
                            coverage.entry(id).or_default().push(t)
                        }
                        _ => return Err(E::UnmonitoredIntervalOrPortal),
                    }
                    j.use_premise(&w);
                }
                if survey.portals.is_empty() {
                    return Err(E::UnmonitoredIntervalOrPortal);
                }
                for portal in survey.portals.keys() {
                    let spans = coverage
                        .get_mut(portal)
                        .ok_or(E::UnmonitoredIntervalOrPortal)?;
                    spans.sort_unstable();
                    let mut through = when.start;
                    for t in spans {
                        if t.start > through {
                            break;
                        }
                        through = through.max(t.end);
                    }
                    if through < *scene {
                        return Err(E::UnmonitoredIntervalOrPortal);
                    }
                }
                let PerceptObservation::Visual { actors: then, .. } = &self.at(when.start)?.observation
                else {
                    return Err(E::MismatchedPremise);
                };
                let PerceptObservation::Visual { actors: now, .. } = &p.observation else {
                    return Err(E::CueUnavailable);
                };
                let candidates: Vec<EntityRef> = match self.named(figure) {
                    Some(id) => present.contains(id).then_some(id).into_iter().collect(),
                    None => present
                        .iter()
                        .copied()
                        // Build does not change between two looks; a coat can.
                        .filter(|name| {
                            then.iter().any(|a| {
                                self.named(a) == Some(*name) && a.stature == figure.stature
                            })
                        })
                        // A body recognized elsewhere in the same view is not the figure.
                        .filter(|name| {
                            !now.iter()
                                .any(|a| !std::ptr::eq(a, figure) && self.named(a) == Some(*name))
                        })
                        .collect(),
                };
                j.assumptions.insert(TrustAssumption::Survey(room));
                j.latest = j.latest.max(Some(*scene));
                j.conclusion = alternatives(
                    candidates
                        .into_iter()
                        .map(|name| F::Did(Some(name), pred, obj, aspect, TimeSpan::at(*scene))),
                )
                .map_err(|_| E::InconsistentAssumptions)?;
                Ok(j)
            }
            WhoIgnoranceResolve {
                options,
                witness,
                announcement,
            } => {
                let FigureAmong { scene, .. } = options.as_ref() else {
                    return Err(E::MismatchedPremise);
                };
                let mut j = self.check(options, context)?;
                let said = self.check(announcement, context)?;
                let mut names = Vec::new();
                let mut rest = &j.conclusion;
                let event = loop {
                    let (head, tail) = match rest {
                        F::Or(a, b) => (&**a, Some(&**b)),
                        f => (f, None),
                    };
                    let F::Did(Some(name), pred, obj, aspect, t) = head else {
                        return Err(E::MismatchedPremise);
                    };
                    names.push(*name);
                    match tail {
                        Some(next) => rest = next,
                        None => break (*pred, *obj, *aspect, *t),
                    }
                };
                let (pred, obj, aspect, t) = event;
                match &said.conclusion {
                    F::AnnouncedIgnorance(speaker, about, asked)
                        if speaker == witness
                            && **about == F::Did(None, pred, obj, aspect, t)
                            && *asked > *scene => {}
                    _ => return Err(E::WrongAnnouncement),
                }
                let p = self.at(*scene)?;
                let presence = self.leaf(*scene, &CueSelector::Presence(witness))?;
                let (_, survey) = self.room(p)?;
                let recognizes = survey
                    .witness_recognition
                    .get(witness)
                    .ok_or(E::CueUnavailable)?;
                if !(p.place_cue.light_level >= FACE_RECOGNITION_CLARITY_MIN) {
                    return Err(E::CueUnavailable);
                }
                // The witness is not asking about themself.
                names.retain(|name| !recognizes.contains(name) && name != witness);
                let culprit = match names[..] {
                    [one] => one,
                    [] => return Err(E::InconsistentAssumptions),
                    _ => return Err(E::UneliminatedCandidate),
                };
                j.use_premise(&said);
                j.use_premise(&presence);
                j.assumptions
                    .insert(TrustAssumption::SharedView(witness, *scene));
                j.assumptions.insert(TrustAssumption::Trust(witness));
                j.conclusion = F::Did(Some(culprit), pred, obj, aspect, t);
                Ok(j)
            }
            CoPresentWitnessing {
                scene,
                witness,
                event,
            } => {
                let mut j = self.check(event, context)?;
                if j.latest.is_some_and(|s| s > *scene) {
                    return Err(E::MismatchedPremise);
                }
                let p = self.at(*scene)?;
                let presence = self.leaf(*scene, &CueSelector::Presence(witness))?;
                let (pred, obj, aspect, actor) = action(p)?;
                let (_, survey) = self.room(p)?;
                let recognizes = survey
                    .witness_recognition
                    .get(witness)
                    .ok_or(E::CueUnavailable)?;
                if !(p.place_cue.light_level >= FACE_RECOGNITION_CLARITY_MIN) {
                    return Err(E::CueUnavailable);
                }
                let observed = |f: &F| {
                    matches!(f, F::Did(who, op, o, a, t)
                    if (*op,*o,*a,*t) == (pred,obj,aspect,TimeSpan::at(*scene))
                    && (who.is_none() || self.named(actor).is_none() || *who == self.named(actor)))
                };
                match &j.conclusion {
                    F::Did(who, ..)
                        if observed(&j.conclusion)
                            && who.is_none_or(|id| recognizes.contains(id)) =>
                    {
                        j.conclusion = F::Knows(witness, Box::new(j.conclusion));
                    }
                    // Compatibility is non-monotone: weakening a known fact to an arbitrary
                    // disjunction cannot introduce a new possible world. Recompute the actual cast.
                    F::Or(..) => {
                        if !matches!(event.as_ref(), FigureAmong { scene: s, .. } if s == scene) {
                            return Err(E::MismatchedPremise);
                        }
                        fn possible(f: F, witness: ResidentRef) -> F {
                            match f {
                                F::Or(a, b) => F::And(
                                    Box::new(possible(*a, witness)),
                                    Box::new(possible(*b, witness)),
                                ),
                                atom => F::CouldKnow(witness, Box::new(atom)),
                            }
                        }
                        j.conclusion = possible(j.conclusion, witness);
                    }
                    _ => return Err(E::MismatchedPremise),
                }
                j.use_premise(&presence);
                j.assumptions
                    .insert(TrustAssumption::SharedView(witness, *scene));
                Ok(j)
            }
        }
    }
}

/// Check a closed proof. All counterfactual hypotheses must be discharged.
/// Returned trust assumptions are dependencies of the conclusion.
pub fn check_proof(
    log: &[InhabitantPercept],
    endowment: &ResidentEndowment,
    proof: &ProofTerm,
) -> Result<Judgement> {
    Checker { log, endowment }.check(proof, &mut Vec::new())
}

/// Check the entire spoken proposition against a proof. Retains the assumptions
/// so the caller can decide which judgements its assertion policy admits.
pub fn check_deduced_claim(
    log: &[InhabitantPercept],
    endowment: &ResidentEndowment,
    proof: &ProofTerm,
    claim: &ClaimProposition,
) -> Result<Judgement> {
    let judgement = check_proof(log, endowment, proof)?;
    let (formula, polarity) = match &judgement.conclusion {
        F::Not(inner) => (&**inner, false),
        f => (f, true),
    };
    let (subject, predicate, object, aspect) = match *formula {
        F::Did(who, p, o, a, _) => (who, p, o, a),
        F::ExistsActor(Pred::BreakSeal, _, _) | F::PriorSealBreak(..) if polarity =>
            (None, Pred::BreakSeal, "печать", Aspect::Perfective),
        F::ExistsActor(p, o, _) if polarity => (None, p, o, Aspect::Perfective),
        _ => return Err(E::MismatchedPremise),
    };
    let licensed = ClaimProposition {
        subject: subject.map(LexicalEntity::PersonName),
        predicate,
        aspect,
        polarity,
        object: Some(LexicalEntity::ObjectKind(object)),
        place: None,
        instrument: None,
    };
    if *claim != licensed {
        return Err(E::MismatchedPremise);
    }
    Ok(judgement)
}
