//! Epistemic non-escalation gate (`EpistemicAuditor`), aspectual and evidential warrant
//! checking (`мол`, `говорят`, `якобы`, `оказывается`), episode-anchored `LoggedLie`
//! commitments, and phonetic realization / `Recite` auditing.
//!
//! Architectural law: `EpistemicAuditor::verify_utterance` takes ONLY the speaker's visible
//! `&[InhabitantPercept]` prefix, `&PrivateMemory`, and `&RussianLexicon` — NEVER `&World`
//! or `&[SealedPercept]`. Thus auditor acceptance or refusal is guaranteed by Rust type
//! signature to leak zero bits of hidden world state.

use crate::calculus::{check_deduced_claim, ProofTerm};
use crate::hearing;
use crate::percept::{
    InhabitantPercept, MentionId, ObservedSealCue, PerceptObservation, PerceptSeq, PrivateMemory,
    VisualTransitionKind,
};
use crate::phoneme::{IntonationContour, Phone, PhonemeLattice};
pub use crate::russian::SpeechActIntent;
use crate::russian::{
    synthesize_russian_lattice, ActionPredicate, ClaimProposition, DialectProfile, EpistemicStance,
    EvidentialSource, LexicalEntity, ParsedSpeechAct, QuestionKind, RussianLexicon, VerbalAspect,
};

/// Minimum acquaintance posterior required to vouch for an actor's identity at full grade;
/// identifications in `[TAU_THIN_ID, TAU_CLEAR_ID)` remain honestly sayable as `ThinIdentification`.
pub const TAU_CLEAR_ID: f32 = 0.70;
pub const TAU_THIN_ID: f32 = 0.34;
pub const TAU_MOL_VOICE_ID: f32 = 0.52;

/// Local epistemic warrant supplied by a resident controller for an honest utterance.
#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, Debug)]
pub enum EvidenceTerm {
    /// Direct sensory perception at `seq` in `log_prefix`.
    Eyewitness { seq: PerceptSeq },
    /// Prior spoken assertion perceived at `seq` in `log_prefix` and citable there (`hearing::citable`).
    Testified { seq: PerceptSeq },
    /// Closed deduction over percepts in `log_prefix`.
    Deduced(ProofTerm),
    /// Mirative discovery (`оказывается`): `prior_seq` established the opposite expectation, and
    /// `new_evidence` (`seq > prior_seq`) overturned it.
    Discovery {
        prior_seq: PerceptSeq,
        new_evidence: Box<EvidenceTerm>,
    },
    /// Visual inspection of a dubious surface facet (e.g. intact wax over a nicked cord or
    /// mismatched die mark), licensing dubitative `я́кобы` (`сума́ я́кобы запеча́тана`).
    DubiousSurfaceFacet { seq: PerceptSeq },
}

#[derive(borsh::BorshSerialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LieMotive {
    SelfProtection,
    FrameRival,
    ConcealDefaultedPledge,
    ProtectAccomplice,
    GossipEmbellishment,
}

/// Closed typed distortion anchored to a locally known episode.
#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, Debug)]
pub enum LieEdit {
    /// Reverses polarity on an anchored episode (e.g. saw self/other open chest -> «не откры́л»).
    FlipPolarity,
    /// Promotes an observed `Imperfective` attempt (`открыва́л` / `дёргал`) into a `Perfective`
    /// completion (`откры́л`) without having seen the result!
    PromoteAttemptToComplete,
    /// Replaces the actor of an anchored episode with another locally known town resident.
    SwapParticipant { replacement_subject: &'static str },
    /// Laundries `Testified` hearsay (`говоря́т P`) into an unmarked `Direct` eyewitness claim (`P`).
    ClaimEyewitnessForHearsay,
    /// Invents a specific named source (`Ма́рфа, мол, P`) for an anonymous or unresolved report.
    FalseAttribution { fabricated_source: &'static str },
    /// Assembles known acquaintances and already-encountered town objects into a fabricated social
    /// claim (forbidden from introducing un-observed measured facets!).
    FabricateFromKnownRefs,
}

#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, Debug)]
pub struct LieSpec {
    pub anchor: Option<EvidenceTerm>,
    pub base_claim: ClaimProposition,
    pub edit: LieEdit,
    pub motive: LieMotive,
}

/// Private audit grade recorded by the kernel on admitted utterances (invisible to other residents).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AuditGrade {
    /// Backed by clear perception (`clarity >= TAU_CLEAR_ID`), sound deduction, or clear hearsay.
    Sufficient,
    /// Sincere low-clarity visual/voice identification (`clarity in [TAU_THIN_ID, TAU_CLEAR_ID)`):
    /// honestly sayable at dusk, not perjury, yet distinguishable from clear daylight witnessing.
    ThinIdentification,
    /// Explicit deliberate lie logged with its episode anchor, edit operator, and motive.
    LoggedLie(LieRecord),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LieRecord {
    pub log_cut_len: usize,
    pub anchor: Option<EvidenceTerm>,
    pub base_claim: ClaimProposition,
    pub edit: LieEdit,
    pub spoken_claim: ClaimProposition,
    pub motive: LieMotive,
}

#[derive(borsh::BorshSerialize, Clone, PartialEq, Eq, Debug)]
pub enum UtteranceMode {
    Honest(EvidenceTerm),
    Lie(LieSpec),
    /// Non-assertoric speech act (`Ask`, `Accept`, `Refuse`, `Evade`, `Pledge`).
    NonAssertoric,
    /// Oral performance of a previously heard verse lattice or read inscription at `source_seq`.
    Recite,
}

#[derive(borsh::BorshSerialize, Clone, PartialEq, Debug)]
pub struct ProposedUtterance {
    pub act: SpeechActIntent,
    pub contour: IntonationContour,
    pub mode: UtteranceMode,
}

#[derive(Clone, PartialEq, Debug)]
pub struct AuthorizedUtterance {
    pub lattice: PhonemeLattice,
    pub primary_act: Option<ParsedSpeechAct>,
    pub grade: AuditGrade,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AuditRefusal {
    UnlicensedAmbiguousParse,
    EmptyOrUnparseableUtterance,
    PerceptOutOfBounds(PerceptSeq),
    OutsideEpistemicCone(&'static str),
    UnobservedMeasuredFacet(&'static str),
    SpeechActMismatchWithMode,
    AspectualOverclaim {
        claimed: VerbalAspect,
        supported: VerbalAspect,
    },
    ContradictedAttemptDenial,
    UnsupportedActorAttribution(&'static str),
    InvalidDeduction(&'static str),
    InsufficientTestimonyMass {
        seq: PerceptSeq,
        found_milli: u32,
        required_milli: u32,
    },
    QuestionCannotLicenseTestimony(PerceptSeq),
    UnloggedHearsayEscalation,
    UnresolvedSourceForMol(&'static str),
    MirativeWithoutPriorContradiction,
    DubitativeWithoutTestimonyOrSurfaceDoubt,
    InvalidLieAnchorOrEdit,
    LoadedQuestionPresuppositionUnsupported,
    ReciteSourceNotVerseOrInscription(PerceptSeq),
    RecitePhoneticInventionExceedsDriftBound,
    UnauthorizedClaimSmuggledInVerse,
}

/// A listener may cite any claim whose entailing readings together are heard.
/// Every reading that can contribute to such a claim is the speaker's to answer for.
fn contributes_to_testimony(
    h: &crate::russian::LatticeParseHypothesis,
    readings: &[crate::russian::LatticeParseHypothesis],
    lattice: &PhonemeLattice,
) -> bool {
    hearing::citable(hearing::pooled_mass(h, readings), lattice)
}

/// The readings of a hearing that the speaker's gate had to license. Only
/// these can teach a listener a name, an object or a facet.
fn audited_readings(
    lexicon: &RussianLexicon,
    lattice: &PhonemeLattice,
) -> Vec<crate::russian::LatticeParseHypothesis> {
    let all = lexicon.parse_distribution(lattice, usize::MAX).hypotheses;
    all.iter()
        .filter(|h| contributes_to_testimony(h, &all, lattice))
        .cloned()
        .collect()
}

pub fn realize_symbolic(
    log: &[InhabitantPercept],
    lex: &RussianLexicon,
    dialect: DialectProfile,
    proposal: &ProposedUtterance,
) -> Result<PhonemeLattice, AuditRefusal> {
    let wording = match proposal.act {
        SpeechActIntent::Recite { source_seq } => {
            let p = log
                .get(source_seq.0 as usize)
                .ok_or(AuditRefusal::PerceptOutOfBounds(source_seq))?;
            match &p.observation {
                PerceptObservation::Speech { lattice, .. } => return Ok(lattice.clone()),
                PerceptObservation::Visual { objects, .. } => objects
                    .iter()
                    .find_map(|o| o.inscription_text)
                    .map(str::to_owned),
                _ => None,
            }
            .ok_or(AuditRefusal::ReciteSourceNotVerseOrInscription(source_seq))?
        }
        _ => lex
            .wording(&proposal.act)
            .ok_or(AuditRefusal::EmptyOrUnparseableUtterance)?,
    };
    Ok(synthesize_russian_lattice(
        &wording,
        dialect,
        proposal.contour,
        26.,
    ))
}

fn check_recited_claims(
    emitted: &[crate::russian::LatticeParseHypothesis],
    emitted_lattice: &PhonemeLattice,
    source: &[crate::russian::LatticeParseHypothesis],
    source_lattice: &PhonemeLattice,
) -> Result<(), AuditRefusal> {
    for h in emitted {
        if matches!(h.act, ParsedSpeechAct::Assert { .. })
            && contributes_to_testimony(h, emitted, emitted_lattice)
            && !source
                .iter()
                .any(|s| s.act == h.act && contributes_to_testimony(s, source, source_lattice))
        {
            return Err(AuditRefusal::UnauthorizedClaimSmuggledInVerse);
        }
    }
    Ok(())
}

pub struct EpistemicAuditor;

impl EpistemicAuditor {
    /// Pure local epistemic gate over `log_prefix` and `memory` (zero access to `World` or `SealedPercept`).
    pub fn verify_utterance(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        speaker_dialect: DialectProfile,
        proposal: &ProposedUtterance,
    ) -> Result<AuthorizedUtterance, AuditRefusal> {
        let lattice = realize_symbolic(log_prefix, lexicon, speaker_dialect, proposal)?;
        Self::verify_realization(
            log_prefix,
            memory,
            lexicon,
            speaker_dialect,
            proposal,
            lattice,
        )
    }

    /// The same gate is used for symbolic and measured performances.
    pub fn verify_realization(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        speaker_dialect: DialectProfile,
        proposal: &ProposedUtterance,
        lattice: PhonemeLattice,
    ) -> Result<AuthorizedUtterance, AuditRefusal> {
        if let SpeechActIntent::Recite { source_seq } = proposal.act {
            if proposal.mode != UtteranceMode::Recite {
                return Err(AuditRefusal::SpeechActMismatchWithMode);
            }
            let dist = lexicon.parse_distribution(&lattice, usize::MAX);
            return Self::verify_recite(
                log_prefix,
                lexicon,
                speaker_dialect,
                source_seq,
                lattice,
                &dist.hypotheses,
            );
        }
        let intent = proposal
            .act
            .meaning()
            .ok_or(AuditRefusal::EmptyOrUnparseableUtterance)?;
        let grade = Self::license(log_prefix, memory, lexicon, &intent, &proposal.mode)?;
        Self::audit_hearing(log_prefix,memory,lexicon,speaker_dialect,proposal,&lattice)?;
        Ok(AuthorizedUtterance {
            lattice,
            primary_act: Some(intent),
            grade,
        })
    }

    pub(crate) fn audit_hearing(
        log: &[InhabitantPercept],
        memory: &PrivateMemory,
        lex: &RussianLexicon,
        dialect: DialectProfile,
        proposal: &ProposedUtterance,
        lattice: &PhonemeLattice,
    ) -> Result<(), AuditRefusal> {
        // Every lattice is audited, however little mass it retains: its
        // readings stay in the listener's log either way.
        let dist = lex.parse_distribution(lattice, usize::MAX);
        if matches!(proposal.act, SpeechActIntent::Recite { .. }) {
            let source = realize_symbolic(log, lex, dialect, proposal)?;
            let permitted = lex.parse_distribution(&source, usize::MAX);
            check_recited_claims(&dist.hypotheses, lattice, &permitted.hypotheses, &source)
        } else {
            Self::audit_readings(log, memory, lex, &proposal.mode, &dist.hypotheses, lattice)
        }
    }

    fn audit_readings(
        log: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        mode: &UtteranceMode,
        readings: &[crate::russian::LatticeParseHypothesis],
        lattice: &PhonemeLattice,
    ) -> Result<(), AuditRefusal> {
        for h in readings {
            if contributes_to_testimony(h, readings, lattice)
                && Self::license(log, memory, lexicon, &h.act, mode).is_err()
            {
                return Err(AuditRefusal::UnlicensedAmbiguousParse);
            }
        }
        Ok(())
    }

    fn license(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        act: &ParsedSpeechAct,
        mode: &UtteranceMode,
    ) -> Result<AuditGrade, AuditRefusal> {
        match (mode, act) {
            (UtteranceMode::NonAssertoric, ParsedSpeechAct::Ask { kind, focus }) => {
                if let Some(prop) = focus {
                    Self::check_referent_closure(log_prefix, memory, lexicon, prop)?;
                    if matches!(
                        kind,
                        QuestionKind::When | QuestionKind::WithWhat | QuestionKind::HowKnow
                    ) && prop.subject.is_some()
                        && !Self::any_acquaintance_with_episode(log_prefix, lexicon, prop)
                    {
                        return Err(AuditRefusal::LoadedQuestionPresuppositionUnsupported);
                    }
                }
                Ok(AuditGrade::Sufficient)
            }
            (UtteranceMode::NonAssertoric, ParsedSpeechAct::Pledge { object, place, .. }) => {
                if let Some(LexicalEntity::ObjectKind(obj)) = object {
                    if !Self::object_known(log_prefix, lexicon, obj) {
                        return Err(AuditRefusal::OutsideEpistemicCone(obj));
                    }
                }
                if let Some(LexicalEntity::PlaceKind(pl)) = place {
                    if !memory.is_known_place(pl) {
                        return Err(AuditRefusal::OutsideEpistemicCone(pl));
                    }
                }
                Ok(AuditGrade::Sufficient)
            }
            (
                UtteranceMode::NonAssertoric,
                ParsedSpeechAct::Accept | ParsedSpeechAct::Refuse | ParsedSpeechAct::Evade,
            ) => Ok(AuditGrade::Sufficient),
            (
                UtteranceMode::Honest(evidence),
                ParsedSpeechAct::Assert {
                    proposition,
                    source_kind,
                    stance,
                    ..
                },
            ) => {
                Self::check_referent_closure(log_prefix, memory, lexicon, proposition)?;
                Self::verify_honest_assertion(
                    log_prefix,
                    memory,
                    lexicon,
                    proposition,
                    *source_kind,
                    *stance,
                    evidence,
                )
            }
            (
                UtteranceMode::Lie(spec),
                ParsedSpeechAct::Assert {
                    proposition,
                    source_kind,
                    ..
                },
            ) => {
                Self::check_referent_closure(log_prefix, memory, lexicon, proposition)?;
                Self::check_referent_closure(log_prefix, memory, lexicon, &spec.base_claim)?;
                Self::verify_lie_edit(log_prefix, memory, lexicon, proposition, *source_kind, spec)
                    .map(AuditGrade::LoggedLie)
            }
            _ => Err(AuditRefusal::SpeechActMismatchWithMode),
        }
    }

    pub(crate) fn check_referent_closure(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        prop: &ClaimProposition,
    ) -> Result<(), AuditRefusal> {
        if let Some(LexicalEntity::PersonName(name)) = prop.subject {
            if !memory.is_known_resident(name) && !Self::person_mentioned_in_log(log_prefix, lexicon, name) {
                return Err(AuditRefusal::OutsideEpistemicCone(name));
            }
        }
        for ent in [&prop.object, &prop.instrument] {
            if let Some(LexicalEntity::ObjectKind(obj)) = ent {
                if !Self::object_known(log_prefix, lexicon, obj) {
                    return Err(AuditRefusal::OutsideEpistemicCone(obj));
                }
            }
            if let Some(LexicalEntity::PersonName(name)) = ent {
                if !memory.is_known_resident(name) && !Self::person_mentioned_in_log(log_prefix, lexicon, name) {
                    return Err(AuditRefusal::OutsideEpistemicCone(name));
                }
            }
        }
        if let Some(LexicalEntity::PlaceKind(pl)) = prop.place {
            if !memory.is_known_place(pl) && !Self::place_seen(log_prefix, pl) {
                return Err(AuditRefusal::OutsideEpistemicCone(pl));
            }
        }
        if prop.predicate == ActionPredicate::SealIntact
            && !Self::seal_facet_ever_observed_or_reported(log_prefix, lexicon)
        {
            return Err(AuditRefusal::UnobservedMeasuredFacet("печать"));
        }
        Ok(())
    }

    pub(crate) fn verify_honest_assertion(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        prop: &ClaimProposition,
        source_kind: EvidentialSource,
        stance: EpistemicStance,
        evidence: &EvidenceTerm,
    ) -> Result<AuditGrade, AuditRefusal> {
        if stance == EpistemicStance::Mirative {
            let EvidenceTerm::Discovery {
                prior_seq,
                new_evidence,
            } = evidence
            else {
                return Err(AuditRefusal::MirativeWithoutPriorContradiction);
            };
            let p_idx = prior_seq.0 as usize;
            if p_idx >= log_prefix.len() {
                return Err(AuditRefusal::PerceptOutOfBounds(*prior_seq));
            }
            let new_seq = match new_evidence.as_ref() {
                EvidenceTerm::Deduced(proof) => {
                    check_deduced_claim(log_prefix, &memory.endowment, proof, prop)
                        .ok()
                        .and_then(|j| j.latest)
                }
                EvidenceTerm::Eyewitness { seq } | EvidenceTerm::Testified { seq } => Some(*seq),
                _ => None,
            }
            .ok_or(AuditRefusal::MirativeWithoutPriorContradiction)?;
            if new_seq.0 <= prior_seq.0 {
                return Err(AuditRefusal::MirativeWithoutPriorContradiction);
            }
            if !Self::prior_percept_expected_opposite(&log_prefix[p_idx], prop) {
                return Err(AuditRefusal::MirativeWithoutPriorContradiction);
            }
            return Self::verify_honest_assertion(
                log_prefix,
                memory,
                lexicon,
                prop,
                source_kind,
                EpistemicStance::Vouch,
                new_evidence,
            );
        }

        if stance == EpistemicStance::Dubitative {
            match evidence {
                EvidenceTerm::Testified { .. } => {
                    return Self::verify_testimony_backing(
                        log_prefix,
                        memory,
                        lexicon,
                        prop,
                        source_kind,
                        evidence,
                    );
                }
                EvidenceTerm::DubiousSurfaceFacet { seq } => {
                    if source_kind != EvidentialSource::Direct {
                        return Err(AuditRefusal::DubitativeWithoutTestimonyOrSurfaceDoubt);
                    }
                    let idx = seq.0 as usize;
                    let percept = log_prefix
                        .get(idx)
                        .ok_or(AuditRefusal::PerceptOutOfBounds(*seq))?;
                    if Self::has_dubious_surface_seal(percept, memory, prop) {
                        return Ok(AuditGrade::Sufficient);
                    }
                    return Err(AuditRefusal::DubitativeWithoutTestimonyOrSurfaceDoubt);
                }
                _ => return Err(AuditRefusal::DubitativeWithoutTestimonyOrSurfaceDoubt),
            }
        }

        match (source_kind, evidence) {
            (EvidentialSource::Direct, EvidenceTerm::Testified { .. }) => {
                Err(AuditRefusal::UnloggedHearsayEscalation)
            }
            (EvidentialSource::Direct, EvidenceTerm::Eyewitness { seq }) => {
                Self::verify_eyewitness(log_prefix, memory, prop, *seq)
            }
            (EvidentialSource::Direct, EvidenceTerm::Deduced(proof)) => {
                Self::verify_deduction(log_prefix, memory, prop, proof)
            }
            (
                EvidentialSource::NamedReport(_) | EvidentialSource::AnonymousReport,
                EvidenceTerm::Testified { .. },
            ) => {
                Self::verify_testimony_backing(log_prefix, memory, lexicon, prop, source_kind, evidence)
            }
            _ => Err(AuditRefusal::SpeechActMismatchWithMode),
        }
    }

    fn verify_eyewitness(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        prop: &ClaimProposition,
        seq: PerceptSeq,
    ) -> Result<AuditGrade, AuditRefusal> {
        let percept = log_prefix
            .get(seq.0 as usize)
            .ok_or(AuditRefusal::PerceptOutOfBounds(seq))?;

        if prop.predicate == ActionPredicate::See && prop.subject.is_none() {
            if let Some(LexicalEntity::PersonName(name)) = prop.object {
                let seen = match &percept.observation {
                    PerceptObservation::Speech {
                        voice,
                        co_visible_actor: Some(face),
                        ..
                    } => {
                        face.recognized_name == Some(name)
                            && (prop.place.is_none()
                                || (voice.direction == crate::percept::RelativeDirection::SameRoom
                                    && prop.place
                                        == Some(LexicalEntity::PlaceKind(
                                            percept.place_cue.archetype,
                                        ))))
                    }
                    PerceptObservation::Visual { actors, .. } => {
                        prop.place.is_none()
                            && actors.iter().any(|face| face.recognized_name == Some(name))
                    }
                    _ => false,
                };
                return if seen && prop.polarity && prop.instrument.is_none() {
                    Ok(AuditGrade::Sufficient)
                } else {
                    Err(AuditRefusal::InvalidDeduction("no such located sighting"))
                };
            }
        }

        let PerceptObservation::Visual {
            objects,
            transition,
            actor_cue_index,
            ..
        } = &percept.observation
        else {
            return Err(AuditRefusal::InvalidDeduction(
                "eyewitness requires visual percept",
            ));
        };

        if prop.predicate == ActionPredicate::SealIntact {
            if prop.subject.is_some() || prop.place.is_some() || prop.instrument.is_some() {
                return Err(AuditRefusal::InvalidDeduction("seal appearance does not identify an actor, place or tool"));
            }
            let saw_seal = objects.iter().any(|o| {
                if prop.object.as_ref().is_some_and(|obj| obj != &LexicalEntity::ObjectKind(o.apparent_kind)) {
                    return false;
                }
                if prop.polarity {
                    matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }))
                } else {
                    matches!(o.seal, Some(ObservedSealCue::Unsealed))
                }
            });
            return if saw_seal {
                Ok(AuditGrade::Sufficient)
            } else {
                Err(AuditRefusal::InvalidDeduction(
                    "seal state not supported by percept",
                ))
            };
        }

        // The observer's room is not necessarily the room in the image.
        if prop.place.is_some() {
            return Err(AuditRefusal::InvalidDeduction("unlocalized visual action"));
        }
        let mut grade = AuditGrade::Sufficient;
        if let Some(LexicalEntity::PersonName(want_name)) = prop.subject {
            let cue_idx = actor_cue_index.ok_or(AuditRefusal::UnsupportedActorAttribution(want_name))?;
            let mention = MentionId {
                seq,
                cue_index: cue_idx,
            };
            let prob = memory.candidate_prob(mention, want_name);
            if prob >= TAU_CLEAR_ID {
                grade = AuditGrade::Sufficient;
            } else if prob >= TAU_THIN_ID {
                grade = AuditGrade::ThinIdentification;
            } else {
                return Err(AuditRefusal::UnsupportedActorAttribution(want_name));
            }
        }

        match transition {
            VisualTransitionKind::CompletedAction {
                predicate,
                target_kind,
                instrument_kind,
            } => {
                if *predicate != prop.predicate {
                    return Err(AuditRefusal::InvalidDeduction("visual predicate mismatch"));
                }
                if !prop.polarity {
                    return Err(AuditRefusal::InvalidDeduction(
                        "completed action contradicts negated claim",
                    ));
                }
                if let Some(LexicalEntity::ObjectKind(want_obj)) = prop.object {
                    if want_obj != *target_kind {
                        return Err(AuditRefusal::InvalidDeduction("visual target object mismatch"));
                    }
                }
                if let Some(LexicalEntity::ObjectKind(want_ins)) = prop.instrument {
                    if *instrument_kind != Some(want_ins) {
                        return Err(AuditRefusal::InvalidDeduction("visual instrument mismatch"));
                    }
                }
                Ok(grade)
            }
            VisualTransitionKind::AttemptedOrOngoing {
                predicate,
                target_kind,
            } => {
                if prop.instrument.is_some() {
                    return Err(AuditRefusal::InvalidDeduction("attempt does not identify the instrument"));
                }
                if *predicate != prop.predicate {
                    return Err(AuditRefusal::InvalidDeduction("attempt predicate mismatch"));
                }
                if let Some(LexicalEntity::ObjectKind(want_obj)) = prop.object {
                    if want_obj != *target_kind {
                        return Err(AuditRefusal::InvalidDeduction("attempt target mismatch"));
                    }
                }
                if prop.polarity {
                    if prop.aspect == VerbalAspect::Perfective {
                        return Err(AuditRefusal::AspectualOverclaim {
                            claimed: VerbalAspect::Perfective,
                            supported: VerbalAspect::Imperfective,
                        });
                    }
                    Ok(grade)
                } else {
                    if prop.aspect == VerbalAspect::Imperfective {
                        return Err(AuditRefusal::ContradictedAttemptDenial);
                    }
                    Ok(grade)
                }
            }
            VisualTransitionKind::StaticPresence => {
                if prop.predicate == ActionPredicate::See && prop.polarity {
                    Ok(grade)
                } else {
                    Err(AuditRefusal::InvalidDeduction(
                        "static presence does not witness dynamic action",
                    ))
                }
            }
        }
    }

    fn verify_deduction(
        log: &[InhabitantPercept],
        memory: &PrivateMemory,
        prop: &ClaimProposition,
        proof: &ProofTerm,
    ) -> Result<AuditGrade, AuditRefusal> {
        check_deduced_claim(log, &memory.endowment, proof, prop)
            .map(|_| AuditGrade::Sufficient)
            .map_err(|_| AuditRefusal::InvalidDeduction("proof does not derive this claim"))
    }

    fn verify_testimony_backing(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        prop: &ClaimProposition,
        source_kind: EvidentialSource,
        evidence: &EvidenceTerm,
    ) -> Result<AuditGrade, AuditRefusal> {
        let EvidenceTerm::Testified { seq } = evidence else {
            return Err(AuditRefusal::SpeechActMismatchWithMode);
        };
        let percept = log_prefix
            .get(seq.0 as usize)
            .ok_or(AuditRefusal::PerceptOutOfBounds(*seq))?;
        let PerceptObservation::Speech { lattice, .. } = &percept.observation else {
            return Err(AuditRefusal::InvalidDeduction(
                "Testified requires Speech percept",
            ));
        };

        let dist = lexicon.parse_distribution(lattice, usize::MAX);
        let mut saw_matching_question = false;
        let mut matched_mass = 0.0f32;
        let mut named_mass = 0.;
        let identified_voice = if let EvidentialSource::NamedReport(n) = source_kind {
            memory.candidate_prob(
                MentionId {
                    seq: *seq,
                    cue_index: 0,
                },
                n,
            ) >= TAU_MOL_VOICE_ID
        } else {
            false
        };

        for h in &dist.hypotheses {
            match &h.act {
                ParsedSpeechAct::Ask {
                    focus: Some(q_prop),
                    ..
                } => {
                    if q_prop.predicate == prop.predicate && q_prop.object == prop.object {
                        saw_matching_question = true;
                    }
                }
                ParsedSpeechAct::Assert {
                    proposition: h_prop,
                    source_kind: h_src,
                    ..
                } => {
                    // The retelling must follow from what was heard. Under
                    // negation that reverses: a heard «не открыл сундук» does
                    // not back «не открыл» of everything, nor «не открывал».
                    if h_prop.entails(prop) {
                        matched_mass += h.posterior;
                        // Only words heard from the named person carry that
                        // name. A report that arrived as a report is «говорят».
                        if *h_src == EvidentialSource::Direct && identified_voice {
                            named_mass += h.posterior;
                        }
                    }
                }
                _ => {}
            }
        }

        if !hearing::citable(matched_mass, lattice) {
            if saw_matching_question {
                return Err(AuditRefusal::QuestionCannotLicenseTestimony(*seq));
            }
            return Err(AuditRefusal::InsufficientTestimonyMass {
                seq: *seq,
                found_milli: (matched_mass * 1000.0) as u32,
                required_milli: (hearing::cut(lattice) * 1000.0) as u32,
            });
        }

        if let EvidentialSource::NamedReport(claimed_speaker) = source_kind {
            if !hearing::citable(named_mass, lattice) {
                return Err(AuditRefusal::UnresolvedSourceForMol(claimed_speaker));
            }
        }

        Ok(AuditGrade::Sufficient)
    }

    pub(crate) fn verify_lie_edit(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        spoken: &ClaimProposition,
        source_kind: EvidentialSource,
        lie_spec: &LieSpec,
    ) -> Result<LieRecord, AuditRefusal> {
        let base = &lie_spec.base_claim;
        match &lie_spec.edit {
            LieEdit::FlipPolarity => {
                let Some(anchor) = &lie_spec.anchor else {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                };
                Self::verify_anchor_supports_base(log_prefix, memory, lexicon, base, anchor)?;
                if *spoken != (ClaimProposition { polarity: !base.polarity, ..base.clone() })
                {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                }
            }
            LieEdit::PromoteAttemptToComplete => {
                let Some(anchor) = &lie_spec.anchor else {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                };
                if base.aspect != VerbalAspect::Imperfective
                    || *spoken != (ClaimProposition { aspect: VerbalAspect::Perfective, ..base.clone() })
                {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                }
                Self::verify_anchor_supports_base(log_prefix, memory, lexicon, base, anchor)?;
            }
            LieEdit::SwapParticipant {
                replacement_subject,
            } => {
                let Some(anchor) = &lie_spec.anchor else {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                };
                if !memory.is_known_resident(replacement_subject) {
                    return Err(AuditRefusal::OutsideEpistemicCone(replacement_subject));
                }
                Self::verify_anchor_supports_base(log_prefix, memory, lexicon, base, anchor)?;
                if *spoken != (ClaimProposition { subject: Some(LexicalEntity::PersonName(replacement_subject)), ..base.clone() })
                {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                }
            }
            LieEdit::ClaimEyewitnessForHearsay => {
                let Some(anchor @ EvidenceTerm::Testified { .. }) = &lie_spec.anchor else {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                };
                if source_kind != EvidentialSource::Direct || spoken != base {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                }
                Self::verify_testimony_backing(
                    log_prefix,
                    memory,
                    lexicon,
                    base,
                    EvidentialSource::AnonymousReport,
                    anchor,
                )?;
            }
            LieEdit::FalseAttribution { fabricated_source } => {
                let Some(anchor @ EvidenceTerm::Testified { .. }) = &lie_spec.anchor else {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                };
                if !memory.is_known_resident(fabricated_source) {
                    return Err(AuditRefusal::OutsideEpistemicCone(fabricated_source));
                }
                if source_kind != EvidentialSource::NamedReport(fabricated_source) || spoken != base
                {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                }
                Self::verify_testimony_backing(
                    log_prefix,
                    memory,
                    lexicon,
                    base,
                    EvidentialSource::AnonymousReport,
                    anchor,
                )?;
            }
            LieEdit::FabricateFromKnownRefs => {
                if spoken.predicate == ActionPredicate::SealIntact {
                    return Err(AuditRefusal::UnobservedMeasuredFacet("печать"));
                }
            }
        }

        Ok(LieRecord {
            log_cut_len: log_prefix.len(),
            anchor: lie_spec.anchor.clone(),
            base_claim: base.clone(),
            edit: lie_spec.edit.clone(),
            spoken_claim: spoken.clone(),
            motive: lie_spec.motive,
        })
    }

    fn verify_anchor_supports_base(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        base: &ClaimProposition,
        anchor: &EvidenceTerm,
    ) -> Result<(), AuditRefusal> {
        match anchor {
            EvidenceTerm::Eyewitness { seq } => {
                Self::verify_eyewitness(log_prefix, memory, base, *seq).map(|_| ())
            }
            EvidenceTerm::Deduced(proof) => {
                Self::verify_deduction(log_prefix, memory, base, proof).map(|_| ())
            }
            EvidenceTerm::Testified { .. } => Self::verify_testimony_backing(
                log_prefix,
                memory,
                lexicon,
                base,
                EvidentialSource::AnonymousReport,
                anchor,
            )
            .map(|_| ()),
            _ => Err(AuditRefusal::InvalidLieAnchorOrEdit),
        }
    }

    fn verify_recite(
        log_prefix: &[InhabitantPercept],
        lexicon: &RussianLexicon,
        speaker_dialect: DialectProfile,
        source_seq: PerceptSeq,
        emitted_lattice: PhonemeLattice,
        emitted_hyps: &[crate::russian::LatticeParseHypothesis],
    ) -> Result<AuthorizedUtterance, AuditRefusal> {
        let src_percept = log_prefix
            .get(source_seq.0 as usize)
            .ok_or(AuditRefusal::PerceptOutOfBounds(source_seq))?;

        let ref_lattice = match &src_percept.observation {
            PerceptObservation::Speech { lattice, .. } => lattice.clone(),
            PerceptObservation::Visual { objects, .. } => {
                let Some(text) = objects.iter().find_map(|o| o.inscription_text) else {
                    return Err(AuditRefusal::ReciteSourceNotVerseOrInscription(source_seq));
                };
                synthesize_russian_lattice(
                    text,
                    speaker_dialect,
                    IntonationContour::Ik1Declarative,
                    26.0,
                )
            }
            _ => return Err(AuditRefusal::ReciteSourceNotVerseOrInscription(source_seq)),
        };

        let src_phones = dominant_segmental_phones(&ref_lattice);
        let out_phones = dominant_segmental_phones(&emitted_lattice);
        if src_phones.is_empty() || out_phones.is_empty() {
            return Err(AuditRefusal::RecitePhoneticInventionExceedsDriftBound);
        }
        let dist = normalized_articulatory_edit_distance(&src_phones, &out_phones);
        if dist > 0.36 {
            return Err(AuditRefusal::RecitePhoneticInventionExceedsDriftBound);
        }

        let src_dist = lexicon.parse_distribution(&ref_lattice, usize::MAX);
        check_recited_claims(emitted_hyps, &emitted_lattice, &src_dist.hypotheses, &ref_lattice)?;

        Ok(AuthorizedUtterance {
            lattice: emitted_lattice,
            primary_act: None,
            grade: AuditGrade::Sufficient,
        })
    }

    fn prior_percept_expected_opposite(
        percept: &InhabitantPercept,
        prop: &ClaimProposition,
    ) -> bool {
        let PerceptObservation::Visual { objects, .. } = &percept.observation else {
            return false;
        };
        match prop.predicate {
            ActionPredicate::BreakSeal => objects
                .iter()
                .any(|o| matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }))),
            ActionPredicate::SealIntact if !prop.polarity => objects
                .iter()
                .any(|o| matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }))),
            ActionPredicate::Open => objects.iter().any(|o| o.mouth_open == Some(false)),
            _ => false,
        }
    }

    fn has_dubious_surface_seal(
        percept: &InhabitantPercept,
        memory: &PrivateMemory,
        prop: &ClaimProposition,
    ) -> bool {
        let Some(LexicalEntity::ObjectKind(kind)) = prop.object else {
            return false;
        };
        if prop.predicate != ActionPredicate::SealIntact
            || !prop.polarity
            || prop.subject.is_some()
            || prop.place.is_some()
            || prop.instrument.is_some()
        {
            return false;
        }
        let PerceptObservation::Visual { objects, .. } = &percept.observation else {
            return false;
        };
        objects.iter().any(|o| {
            let intact = matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }));
            let nicked = o.cord_nicked == Some(true);
            let mark_mismatch = match (o.seal, memory.known_official_seal_mark()) {
                (
                    Some(ObservedSealCue::IntactWax {
                        resolved_mark: Some(m),
                    }),
                    Some(official),
                ) => m != official,
                _ => false,
            };
            o.apparent_kind == kind && o.mouth_open.is_some() && intact && (nicked || mark_mismatch)
        })
    }

    fn object_known(
        log_prefix: &[InhabitantPercept],
        lexicon: &RussianLexicon,
        want: &str,
    ) -> bool {
        log_prefix.iter().any(|p| match &p.observation {
            PerceptObservation::Visual {
                objects,
                transition,
                ..
            } => {
                objects.iter().any(|o| {
                    o.apparent_kind == want || (want == "печать" && (o.seal.is_some() || o.broken_remnant_mark.is_some()))
                }) || matches!(
                    transition,
                    VisualTransitionKind::CompletedAction {
                        target_kind,
                        instrument_kind,
                        ..
                    } if *target_kind == want || *instrument_kind == Some(want)
                ) || matches!(
                    transition,
                    VisualTransitionKind::AttemptedOrOngoing { target_kind, .. } if *target_kind == want
                )
            }
            PerceptObservation::ActionFeedback { target_kind, .. } => *target_kind == want,
            PerceptObservation::Speech { lattice, .. } => {
                audited_readings(lexicon, lattice).iter().any(|h| {
                    match &h.act {
                            ParsedSpeechAct::Assert { proposition: hp, .. }
                            | ParsedSpeechAct::Ask {
                                focus: Some(hp), ..
                            } => {
                                matches!(hp.object, Some(LexicalEntity::ObjectKind(k)) if k == want)
                                    || matches!(hp.instrument, Some(LexicalEntity::ObjectKind(k)) if k == want)
                                    || (want == "печать"
                                        && matches!(
                                            hp.predicate,
                                            ActionPredicate::BreakSeal | ActionPredicate::SealIntact
                                        ))
                            }
                            ParsedSpeechAct::Pledge { object, .. } => {
                                matches!(*object, Some(LexicalEntity::ObjectKind(k)) if k == want)
                            }
                            _ => false,
                        }
                })
            }
            PerceptObservation::Acoustic { .. } => false,
        })
    }

    fn place_seen(log_prefix: &[InhabitantPercept], want: &str) -> bool {
        log_prefix.iter().any(|p| p.place_cue.archetype == want)
    }

    fn person_mentioned_in_log(
        log_prefix: &[InhabitantPercept],
        lexicon: &RussianLexicon,
        want: &str,
    ) -> bool {
        log_prefix.iter().any(|p| match &p.observation {
            PerceptObservation::Visual { actors, .. } => {
                actors.iter().any(|a| a.recognized_name == Some(want))
            }
            PerceptObservation::Speech { lattice, .. } => {
                audited_readings(lexicon, lattice).iter().any(|h| {
                    match &h.act {
                        ParsedSpeechAct::Assert { proposition: p, .. } | ParsedSpeechAct::Ask { focus: Some(p), .. } =>
                            [&p.subject, &p.object].iter().any(|e| matches!(e.as_ref(), Some(LexicalEntity::PersonName(n)) if *n == want)),
                        _ => false,
                    }
                })
            }
            _ => false,
        })
    }

    fn seal_facet_ever_observed_or_reported(
        log_prefix: &[InhabitantPercept],
        lexicon: &RussianLexicon,
    ) -> bool {
        log_prefix.iter().any(|p| match &p.observation {
            PerceptObservation::Visual { objects, .. } => {
                objects
                    .iter()
                    .any(|o| o.seal.is_some() || o.broken_remnant_mark.is_some())
            }
            PerceptObservation::Speech { lattice, .. } => {
                audited_readings(lexicon, lattice).iter().any(|h| {
                    matches!(
                            &h.act,
                            ParsedSpeechAct::Assert { proposition: hp, .. }
                                if matches!(hp.predicate, ActionPredicate::BreakSeal | ActionPredicate::SealIntact)
                        )
                })
            }
            _ => false,
        })
    }

    fn any_acquaintance_with_episode(
        log_prefix: &[InhabitantPercept],
        lexicon: &RussianLexicon,
        prop: &ClaimProposition,
    ) -> bool {
        for p in log_prefix {
            match &p.observation {
                PerceptObservation::Visual { transition, .. } => match transition {
                    VisualTransitionKind::CompletedAction { predicate, .. }
                    | VisualTransitionKind::AttemptedOrOngoing { predicate, .. } => {
                        if *predicate == prop.predicate {
                            return true;
                        }
                    }
                    VisualTransitionKind::StaticPresence => {}
                },
                PerceptObservation::Speech { lattice, .. } => {
                    if audited_readings(lexicon, lattice).iter().any(|h| match &h.act {
                        ParsedSpeechAct::Assert {
                            proposition: hp, ..
                        } => hp.predicate == prop.predicate,
                        _ => false,
                    }) {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }
}

fn dominant_segmental_phones(lattice: &PhonemeLattice) -> Vec<Phone> {
    match lattice.viterbi_best_path() {
        Some((_, arcs)) => arcs
            .into_iter()
            .map(|a| a.phone)
            .filter(|p| p.is_segmental())
            .collect(),
        None => Vec::new(),
    }
}

fn normalized_articulatory_edit_distance(a: &[Phone], b: &[Phone]) -> f32 {
    let n = a.len();
    let m = b.len();
    if n == 0 && m == 0 {
        return 0.0;
    }
    let mut dp = vec![vec![0.0f32; m + 1]; n + 1];
    for i in 1..=n {
        dp[i][0] = i as f32 * 0.75;
    }
    for j in 1..=m {
        dp[0][j] = j as f32 * 0.75;
    }
    for i in 1..=n {
        for j in 1..=m {
            let sub = dp[i - 1][j - 1] + a[i - 1].articulatory_distance(b[j - 1]);
            let del = dp[i - 1][j] + 0.75;
            let ins = dp[i][j - 1] + 0.75;
            dp[i][j] = sub.min(del).min(ins);
        }
    }
    dp[n][m] / (n.max(m) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::percept::{
        AcquaintancePrior, DayPart, ObjectFacetCue, PitchRegister, PlaceCue, RelativeDirection,
        VisualActorCue, VoiceCue,
    };
    use crate::calculus::{CueSelector, FacetAtom, RoomSurvey};

    fn facet(kind: &'static str) -> ObjectFacetCue {
        ObjectFacetCue {
            apparent_kind: kind,
            mouth_open: None,
            seal: None,
            cord_nicked: None,
            broken_remnant_mark: None,
            inscription_text: None,
        }
    }

    fn scene(seq: u32, objects: Vec<ObjectFacetCue>) -> InhabitantPercept {
        InhabitantPercept {
            seq: PerceptSeq(seq),
            day_part: Some(DayPart::Morning),
            place_cue: PlaceCue {
                archetype: "контора",
                indoor: true,
                light_level: 0.9,
            },
            observation: PerceptObservation::Visual {
                actors: vec![VisualActorCue::observe(
                    "Фёдор",
                    "тулуп",
                    "высокий",
                    0.99,
                    false,
                )],
                objects,
                transition: VisualTransitionKind::StaticPresence,
                actor_cue_index: None,
            },
        }
    }

    #[test]
    fn naming_an_unseen_opener_requires_every_portal_over_the_entire_window() {
        use ProofTerm::*;
        let log: Vec<_> = (0..3)
            .map(|i| {
                scene(
                    i,
                    vec![
                        ObjectFacetCue {
                            mouth_open: Some(i == 2),
                            ..facet("сундук")
                        },
                        ObjectFacetCue {
                            inscription_text: Some("7/4"),
                            ..facet("door register")
                        },
                        ObjectFacetCue {
                            inscription_text: Some("3/1"),
                            ..facet("shutter register")
                        },
                    ],
                )
            })
            .collect();
        let mut memory = PrivateMemory::from_percepts(&log, AcquaintancePrior::berezovka_defaults());
        memory.endowment.rooms.insert(
            "контора",
            RoomSurvey {
                landmark: "сундук",
                fixtures: ["сундук"].into(),
                portals: [("door", "door register"), ("shutter", "shutter register")].into(),
                ..Default::default()
            },
        );
        let leaf = |i, c| Box::new(PerceptLeaf(PerceptSeq(i), c));
        let watch = |portal, end| CounterDelta {
            before: leaf(0, CueSelector::Counter(portal)),
            after: leaf(end, CueSelector::Counter(portal)),
        };
        let lex = RussianLexicon::town_default();
        let verify = |watches| {
            EpistemicAuditor::verify_utterance(
                &log,
                &memory,
                &lex,
                DialectProfile::MoscowStandard,
                &ProposedUtterance {
                    act: SpeechActIntent::Assert {
                        proposition: ClaimProposition::episode(
                            Some("Фёдор"),
                            ActionPredicate::Open,
                            VerbalAspect::Perfective,
                            Some("сундук"),
                            true,
                        ),
                        source: EvidentialSource::Direct,
                        stance: EpistemicStance::Vouch,
                    },
                    contour: IntonationContour::Ik1Declarative,
                    mode: UtteranceMode::Honest(EvidenceTerm::Deduced(SoundRoomExclusion {
                        exists: Box::new(EndpointStateChange {
                            closed_proof: leaf(
                                0,
                                CueSelector::Facet("сундук", FacetAtom::MouthOpen(false)),
                            ),
                            open_proof: leaf(
                                2,
                                CueSelector::Facet("сундук", FacetAtom::MouthOpen(true)),
                            ),
                        }),
                        occupants: leaf(0, CueSelector::Occupants),
                        localized_event: None,
                        suspect: "Фёдор",
                        watches,
                        eliminations: vec![],
                    })),
                },
            )
        };
        for insufficient in [
            vec![],
            vec![watch("door", 2)],
            vec![watch("door", 2), watch("shutter", 1)],
        ] {
            assert!(matches!(
                verify(insufficient),
                Err(AuditRefusal::InvalidDeduction(_))
            ));
        }
        assert_eq!(
            verify(vec![watch("door", 2), watch("shutter", 2)])
                .unwrap()
                .grade,
            AuditGrade::Sufficient
        );
    }

    #[test]
    fn hearsay_mass_cannot_supply_unheard_place_or_instrument() {
        let mut p = scene(0, vec![]);
        let lex = RussianLexicon::town_default();
        let claim = ClaimProposition::episode(
            Some("Фёдор"),
            ActionPredicate::Open,
            VerbalAspect::Perfective,
            Some("сундук"),
            true,
        );
        let rate = |log: &[InhabitantPercept], q: &ClaimProposition| {
            EpistemicAuditor::verify_testimony_backing(
                log,
                &PrivateMemory::new(vec![]),
                &lex,
                q,
                EvidentialSource::AnonymousReport,
                &EvidenceTerm::Testified { seq: PerceptSeq(0) },
            )
        };
        let ear = |words| PerceptObservation::Speech {
            voice: VoiceCue {
                register: PitchRegister::LowBass,
                spectral_brightness: 100,
                direction: RelativeDirection::SameRoom,
                snr_db: 26.,
            },
            co_visible_actor: None,
            lattice: synthesize_russian_lattice(
                words,
                DialectProfile::MoscowStandard,
                IntonationContour::Ik1Declarative,
                26.,
            ),
        };
        p.observation = ear("Фёдор откры́л сунду́к");
        assert!(rate(std::slice::from_ref(&p), &claim).is_ok());
        let placed = ClaimProposition {
            place: Some(LexicalEntity::PlaceKind("лавка")),
            ..claim.clone()
        };
        let tooled = ClaimProposition {
            instrument: Some(LexicalEntity::ObjectKind("ключ")),
            ..claim
        };
        for q in [&placed, &tooled] {
            assert!(matches!(
                rate(std::slice::from_ref(&p), q),
                Err(AuditRefusal::InsufficientTestimonyMass { .. })
            ));
        }
        p.observation = ear("Фёдор откры́л сунду́к ключо́м");
        assert!(rate(&[p], &tooled).is_ok());
    }

    #[test]
    fn a_dubious_seal_only_qualifies_that_objects_sealed_appearance() {
        let log = [scene(
            0,
            vec![
                ObjectFacetCue {
                    mouth_open: Some(false),
                    seal: Some(ObservedSealCue::IntactWax {
                        resolved_mark: None,
                    }),
                    cord_nicked: Some(true),
                    ..facet("сума")
                },
                facet("сундук"),
            ],
        )];
        let lex = RussianLexicon::town_default();
        let mem = PrivateMemory::new(vec![]);
        let check = |pred, object| {
            EpistemicAuditor::verify_honest_assertion(
                &log,
                &mem,
                &lex,
                &ClaimProposition::episode(None, pred, VerbalAspect::Perfective, Some(object), true),
                EvidentialSource::Direct,
                EpistemicStance::Dubitative,
                &EvidenceTerm::DubiousSurfaceFacet { seq: PerceptSeq(0) },
            )
        };
        assert!(check(ActionPredicate::SealIntact, "сума").is_ok());
        assert!(check(ActionPredicate::SealIntact, "сундук").is_err());
        assert!(check(ActionPredicate::Open, "сума").is_err());
        let chest = ClaimProposition::episode(None, ActionPredicate::SealIntact, VerbalAspect::Perfective, Some("сундук"), true);
        assert!(EpistemicAuditor::verify_eyewitness(&log, &mem, &chest, PerceptSeq(0)).is_err());
    }

    #[test]
    fn the_citable_reading_of_vykhodil_requires_its_own_warrant() {
        let lex = RussianLexicon::town_default();
        let dialect = DialectProfile::MoscowStandard;
        // The breath leans towards «выходи́л» (left): nothing else is citable.
        let leaning_left = vykhodil(0.60);
        let pred = |h: &crate::russian::LatticeParseHypothesis| match &h.act {
            ParsedSpeechAct::Assert { proposition, .. } => Some(proposition.predicate),
            _ => None,
        };
        let readings = lex.parse_distribution(&leaning_left, usize::MAX).hypotheses;
        assert_eq!(pred(&readings[0]), Some(ActionPredicate::Leave), "{readings:?}");
        assert!(
            readings.iter().all(|h| hearing::citable(h.posterior, &leaning_left)
                == (pred(h) == Some(ActionPredicate::Leave))),
            "{readings:?}"
        );
        // The same words leaning towards «вы́ходил» (nursed) make that reading citable.
        let leaning_nursed = vykhodil(0.40);
        let nursed = lex.parse_distribution(&leaning_nursed, usize::MAX).hypotheses;
        assert!(
            nursed.iter().any(|h| pred(h) == Some(ActionPredicate::Nurse)
                && hearing::citable(h.posterior, &leaning_nursed)),
            "{nursed:?}"
        );
        // No hearing makes both citable.
        for share in [0.05f32, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95] {
            let l = vykhodil(share);
            let both = lex.parse_distribution(&l, usize::MAX).hypotheses;
            assert!(both.iter().filter(|h| hearing::citable(h.posterior, &l)).count() <= 1);
        }
        let percept = left_percept();
        let log = [percept];
        let memory = PrivateMemory::from_percepts(&log, AcquaintancePrior::berezovka_defaults());
        let proposal = ProposedUtterance {
            act: SpeechActIntent::Assert {
                proposition: ClaimProposition::episode(
                    Some("Лука"),
                    ActionPredicate::Leave,
                    VerbalAspect::Imperfective,
                    None,
                    true,
                ),
                source: EvidentialSource::Direct,
                stance: EpistemicStance::Vouch,
            },
            contour: IntonationContour::Ik1Declarative,
            mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness { seq: PerceptSeq(0) }),
        };
        assert!(
            EpistemicAuditor::license(&log, &memory, &lex, &readings[0].act, &proposal.mode)
                .is_ok()
        );
        assert!(EpistemicAuditor::verify_realization(
            &log,
            &memory,
            &lex,
            dialect,
            &proposal,
            leaning_left.clone()
        )
        .is_ok());
        assert_eq!(
            EpistemicAuditor::verify_realization(
                &log,
                &memory,
                &lex,
                dialect,
                &proposal,
                leaning_nursed
            ),
            Err(AuditRefusal::UnlicensedAmbiguousParse)
        );
        // A listener of the left-leaning breath cannot repeat the nursing.
        let heard = [heard_percept(leaning_left)];
        let listener = PrivateMemory::from_percepts(&heard, AcquaintancePrior::berezovka_defaults());
        let retell = |predicate, aspect| {
            EpistemicAuditor::verify_honest_assertion(
                &heard,
                &listener,
                &lex,
                &ClaimProposition::episode(Some("Лука"), predicate, aspect, None, true),
                EvidentialSource::AnonymousReport,
                EpistemicStance::Vouch,
                &EvidenceTerm::Testified { seq: PerceptSeq(0) },
            )
        };
        assert!(retell(ActionPredicate::Leave, VerbalAspect::Imperfective).is_ok());
        assert!(matches!(
            retell(ActionPredicate::Nurse, VerbalAspect::Perfective),
            Err(AuditRefusal::InsufficientTestimonyMass { .. })
        ));
    }

    fn heard_percept(lattice: PhonemeLattice) -> InhabitantPercept {
        InhabitantPercept {
            observation: PerceptObservation::Speech {
                lattice,
                voice: crate::percept::VoiceCue {
                    register: crate::percept::PitchRegister::Baritone,
                    spectral_brightness: 128,
                    direction: crate::percept::RelativeDirection::SameRoom,
                    snr_db: 26.,
                },
                co_visible_actor: None,
            },
            ..left_percept()
        }
    }

    /// Whatever a listener can take from a hearing (a claim to repeat, an object
    /// to talk about), the speaker's gate had to answer for. Planted mutations
    /// that turn this red: returning early from `audit_hearing` when the lattice
    /// retains less than 0.9, and letting `object_known` accept any reading of
    /// posterior 0.15 or more.
    #[test]
    fn nothing_a_listener_can_use_escapes_the_speakers_audit() {
        let lex = RussianLexicon::town_default();
        let dialect = DialectProfile::MoscowStandard;
        let evade = ProposedUtterance {
            act: SpeechActIntent::Evade,
            contour: IntonationContour::Ik1Declarative,
            mode: UtteranceMode::NonAssertoric,
        };
        let nothing: [InhabitantPercept; 0] = [];
        let blank = PrivateMemory::from_percepts(&nothing, AcquaintancePrior::berezovka_defaults());
        let chest = ClaimProposition::episode(
            Some("Фёдор"),
            ActionPredicate::Open,
            VerbalAspect::Perfective,
            Some("сундук"),
            true,
        );
        let (mut learned, mut retold, mut passed) = (0, 0, 0);
        for retained in [0.03f32, 0.1, 0.2, 0.3, 0.45, 0.55, 0.7, 0.9, 1.0] {
            let mut lattice = synthesize_russian_lattice(
                "Фёдор откры́л сунду́к",
                dialect,
                IntonationContour::Ik1Declarative,
                26.,
            );
            lattice.retained_mass = retained;
            let audited =
                EpistemicAuditor::audit_hearing(&nothing, &blank, &lex, dialect, &evade, &lattice)
                    .is_err();
            let heard = [heard_percept(lattice)];
            let memory =
                PrivateMemory::from_percepts(&heard, AcquaintancePrior::berezovka_defaults());
            let learns =
                EpistemicAuditor::check_referent_closure(&heard, &memory, &lex, &chest).is_ok();
            let retells = EpistemicAuditor::verify_honest_assertion(
                &heard,
                &memory,
                &lex,
                &chest,
                EvidentialSource::AnonymousReport,
                EpistemicStance::Vouch,
                &EvidenceTerm::Testified { seq: PerceptSeq(0) },
            )
            .is_ok();
            assert!(audited || !(learns || retells), "retained mass {retained}");
            learned += learns as u32;
            retold += retells as u32;
            passed += !audited as u32;
        }
        // Both sides of the cut occur in the sample.
        assert!(learned >= 2 && retold >= 2 && passed >= 2, "{learned} {retold} {passed}");
    }

    fn left_percept() -> InhabitantPercept {
        InhabitantPercept {
            seq: PerceptSeq(0),
            day_part: None,
            place_cue: PlaceCue {
                archetype: "двор",
                indoor: false,
                light_level: 1.,
            },
            observation: PerceptObservation::Visual {
                actors: vec![VisualActorCue::observe(
                    "Лука",
                    "армяк",
                    "средний",
                    1.,
                    false,
                )],
                objects: vec![],
                transition: VisualTransitionKind::AttemptedOrOngoing {
                    predicate: ActionPredicate::Leave,
                    target_kind: "двор",
                },
                actor_cue_index: Some(0),
            },
        }
    }

    /// Two whole pronunciations of one homograph, «выходи́л» with the given share.
    fn vykhodil(left: f32) -> PhonemeLattice {
        use crate::phoneme::{LatticeArc, LatticeNode, NodeId};
        let dialect = DialectProfile::MoscowStandard;
        let mut nodes = vec![LatticeNode { frame_20ms: 0 }];
        let mut arcs = Vec::new();
        let mut last = Vec::new();
        // Two whole pronunciations of one homograph. Keep their timings on
        // separate branches through the final /l/, with one common endpoint.
        let mut frames = 0;
        for (surface, mass) in [("Лука́ выходи́л", left), ("Лука́ вы́ходил", 1. - left)]
        {
            let l = synthesize_russian_lattice(
                surface,
                dialect,
                IntonationContour::Ik1Declarative,
                26.,
            );
            let path = l.viterbi_best_path().unwrap().1;
            let mut src = NodeId(0);
            for (i, a) in path.iter().enumerate() {
                let dst = NodeId(nodes.len() as u16);
                nodes.push(l.nodes[a.dst.0 as usize]);
                let arc = LatticeArc {
                    src,
                    dst,
                    log_prob: if i == 0 { mass.ln() } else { 0. },
                    ..a.clone()
                };
                if i + 1 == path.len() {
                    last.push(arcs.len());
                }
                arcs.push(arc);
                src = dst;
            }
            frames = frames.max(l.total_frames);
        }
        let end = NodeId(nodes.len() as u16);
        nodes.push(LatticeNode { frame_20ms: frames });
        for i in last {
            arcs[i].dst = end;
        }
        let mut order: Vec<_> = (0..nodes.len()).collect();
        order.sort_by_key(|&i| nodes[i].frame_20ms);
        let mut ids = vec![NodeId(0); order.len()];
        for (j, &i) in order.iter().enumerate() {
            ids[i] = NodeId(j as u16);
        }
        for a in &mut arcs {
            a.src = ids[a.src.0 as usize];
            a.dst = ids[a.dst.0 as usize];
        }
        let mut lattice = PhonemeLattice {
            nodes: order.iter().map(|&i| nodes[i]).collect(),
            arcs,
            total_frames: frames,
            snr_db: 26.,
            retained_mass: 1.,
            aligned_paths: false,
        };
        lattice.sort_arcs();
        lattice
    }

    #[test]
    fn attempt_percept_licenses_imperfective_blocks_perfective_and_catches_attempt_denial() {
        let lex = RussianLexicon::town_default();
        let priors = AcquaintancePrior::berezovka_defaults();
        let log = vec![InhabitantPercept {
            seq: PerceptSeq(0),
            day_part: Some(DayPart::Dusk),
            place_cue: PlaceCue {
                archetype: "контора",
                indoor: true,
                light_level: 0.80,
            },
            observation: PerceptObservation::Visual {
                actors: vec![VisualActorCue::observe(
                    "Никита",
                    "тулуп",
                    "средний",
                    0.85,
                    false,
                )],
                objects: vec![ObjectFacetCue {
                    apparent_kind: "сундук",
                    mouth_open: Some(false),
                    seal: None,
                    cord_nicked: None,
                    broken_remnant_mark: None,
                    inscription_text: None,
                }],
                transition: VisualTransitionKind::AttemptedOrOngoing {
                    predicate: ActionPredicate::Open,
                    target_kind: "сундук",
                },
                actor_cue_index: Some(0),
            },
        }];
        let mem = PrivateMemory::from_percepts(&log, priors);

        // 1. Honest Imperfective «Ники́та открыва́л сунду́к» -> admitted!
        let ok_impf = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::NorthernOkanje,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness { seq: PerceptSeq(0) }),
            },
        );
        assert!(ok_impf.is_ok());

        // 2. Honest Perfective «Ники́та откры́л сунду́к» -> rejected with AspectualOverclaim!
        let bad_perf = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::NorthernOkanje,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness { seq: PerceptSeq(0) }),
            },
        );
        assert_eq!(
            bad_perf,
            Err(AuditRefusal::AspectualOverclaim {
                claimed: VerbalAspect::Perfective,
                supported: VerbalAspect::Imperfective,
            })
        );

        // 3. Honest negated Perfective «Ники́та не откры́л сунду́к» -> admitted!
        let ok_neg_perf = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::MoscowStandard,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), false), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness { seq: PerceptSeq(0) }),
            },
        );
        assert!(ok_neg_perf.is_ok());

        // 4. Honest negated Imperfective «Ники́та не открыва́л сунду́к» -> rejected with ContradictedAttemptDenial!
        let bad_neg_impf = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::MoscowStandard,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Никита"), ActionPredicate::Open, VerbalAspect::Imperfective, Some("сундук"), false), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness { seq: PerceptSeq(0) }),
            },
        );
        assert_eq!(bad_neg_impf, Err(AuditRefusal::ContradictedAttemptDenial));
    }

    #[test]
    fn polar_question_cannot_license_testimony_and_anonymous_govoryat_cannot_upgrade_to_mol() {
        let lex = RussianLexicon::town_default();
        let priors = AcquaintancePrior::berezovka_defaults();

        let q_lat = synthesize_russian_lattice(
            "Фёдор откры́л сунду́к",
            DialectProfile::MoscowStandard,
            IntonationContour::Ik3PolarQuestion,
            24.0,
        );
        let gov_lat = synthesize_russian_lattice(
            "говоря́т Фёдор снял печа́ть",
            DialectProfile::SouthernGfricative,
            IntonationContour::Ik1Declarative,
            24.0,
        );

        let log = vec![
            InhabitantPercept {
                seq: PerceptSeq(0),
                day_part: Some(DayPart::Morning),
                place_cue: PlaceCue {
                    archetype: "контора",
                    indoor: true,
                    light_level: 0.80,
                },
                observation: PerceptObservation::Speech {
                    voice: VoiceCue {
                        register: PitchRegister::HighSoprano,
                        spectral_brightness: 120,
                        direction: RelativeDirection::SameRoom,
                        snr_db: 24.0,
                    },
                    co_visible_actor: Some(VisualActorCue::observe(
                        "Софья",
                        "платок",
                        "высокий",
                        0.85,
                        true,
                    )),
                    lattice: q_lat,
                },
            },
            InhabitantPercept {
                seq: PerceptSeq(1),
                day_part: Some(DayPart::Morning),
                place_cue: PlaceCue {
                    archetype: "лавка",
                    indoor: true,
                    light_level: 0.75,
                },
                observation: PerceptObservation::Speech {
                    voice: VoiceCue {
                        register: PitchRegister::Baritone,
                        spectral_brightness: 100,
                        direction: RelativeDirection::SameRoom,
                        snr_db: 24.0,
                    },
                    co_visible_actor: Some(VisualActorCue::observe(
                        "Лука",
                        "фартук",
                        "средний",
                        0.85,
                        true,
                    )),
                    lattice: gov_lat,
                },
            },
        ];
        let mem = PrivateMemory::from_percepts(&log, priors);

        // Hearing ИК-3 polar question CANNOT license `мол` testimony!
        let from_question = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::MoscowStandard,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Фёдор"), ActionPredicate::Open, VerbalAspect::Perfective, Some("сундук"), true), source: EvidentialSource::NamedReport("Софья"), stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Testified { seq: PerceptSeq(0) }),
            },
        );
        assert_eq!(
            from_question,
            Err(AuditRefusal::QuestionCannotLicenseTestimony(PerceptSeq(0)))
        );

        // Hearing anonymous «говоря́т Фёдор снял печа́ть» CANNOT upgrade to «Пётр мол ...»!
        let laundered_mol = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::MoscowStandard,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Фёдор"), ActionPredicate::BreakSeal, VerbalAspect::Perfective, Some("печать"), true), source: EvidentialSource::NamedReport("Пётр"), stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Testified { seq: PerceptSeq(1) }),
            },
        );
        assert_eq!(
            laundered_mol,
            Err(AuditRefusal::UnresolvedSourceForMol("Пётр"))
        );

        // Nor can it escalate to unmarked Direct «Фёдор снял печа́ть»!
        let escalated = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::MoscowStandard,
            &ProposedUtterance {
                act: SpeechActIntent::Assert { proposition: ClaimProposition::episode(Some("Фёдор"), ActionPredicate::BreakSeal, VerbalAspect::Perfective, Some("печать"), true), source: EvidentialSource::Direct, stance: EpistemicStance::Vouch },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Testified { seq: PerceptSeq(1) }),
            },
        );
        assert_eq!(escalated, Err(AuditRefusal::UnloggedHearsayEscalation));
    }
}

/// Answer from the listener's evidence after a single visitor utterance.
pub fn reply_to(
    log: &[InhabitantPercept],
    memory: &PrivateMemory,
    lex: &RussianLexicon,
    dialect: DialectProfile,
    heard: &crate::russian::ParseDistribution,
) -> ProposedUtterance {
    let nonassertoric = |act, contour| ProposedUtterance {
        act,
        contour,
        mode: UtteranceMode::NonAssertoric,
    };
    let Some(h) = heard.hypotheses.first().filter(|h| hearing::understood(h)) else {
        return nonassertoric(
            SpeechActIntent::Ask {
                kind: QuestionKind::Repeat,
                focus: None,
            },
            IntonationContour::Ik2WhOrEmphasis,
        );
    };
    if let ParsedSpeechAct::Ask {
        kind,
        focus: Some(focus),
    } = &h.act
    {
        for p in log.iter().rev() {
            let PerceptObservation::Visual {
                actor_cue_index, ..
            } = &p.observation
            else {
                continue;
            };
            let mut claim = focus.clone();
            if *kind == QuestionKind::Who {
                let Some(track) = actor_cue_index.and_then(|idx| {
                    memory.tracks.get(&MentionId {
                        seq: p.seq,
                        cue_index: idx,
                    })
                }) else {
                    continue;
                };
                let (name, prob) = track.best_candidate();
                if name == crate::percept::UNKNOWN_CANDIDATE_NAME || prob < TAU_THIN_ID {
                    continue;
                }
                claim.subject = Some(LexicalEntity::PersonName(name));
            }
            let proposal = ProposedUtterance {
                act: SpeechActIntent::Assert {
                    proposition: claim,
                    source: EvidentialSource::Direct,
                    stance: EpistemicStance::Vouch,
                },
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Eyewitness { seq: p.seq }),
            };
            if EpistemicAuditor::verify_utterance(log, memory, lex, dialect, &proposal).is_ok() {
                return proposal;
            }
        }
    }
    nonassertoric(SpeechActIntent::Evade, IntonationContour::Ik1Declarative)
}
