//! Epistemic non-escalation gate (`EpistemicAuditor`), aspectual and evidential warrant
//! checking (`мол`, `говорят`, `якобы`, `оказывается`), episode-anchored `LoggedLie`
//! commitments, and phonetic realization / `Recite` auditing.
//!
//! Architectural law: `EpistemicAuditor::verify_utterance` takes ONLY the speaker's visible
//! `&[InhabitantPercept]` prefix, `&PrivateMemory`, and `&RussianLexicon` — NEVER `&World`
//! or `&[SealedPercept]`. Thus auditor acceptance or refusal is guaranteed by Rust type
//! signature to leak zero bits of hidden world state.

use crate::percept::{
    InhabitantPercept, MentionId, ObservedSealCue, PerceptObservation, PerceptSeq, PrivateMemory,
    VisualTransitionKind,
};
use crate::phoneme::{IntonationContour, Phone, PhonemeLattice};
use crate::russian::{
    synthesize_russian_lattice, ActionPredicate, ClaimProposition, DialectProfile, EpistemicStance,
    EvidentialSource, LexicalEntity, ParsedSpeechAct, QuestionKind, RussianLexicon, VerbalAspect,
};

/// Minimum unconditional posterior mass (`P(Assert(p) | lattice)`) required in a listener's
/// speech percept to license honest hearsay repetition (`мол`, `говорят`, `якобы`).
pub const TAU_HEAR: f32 = 0.28;

/// Minimum acquaintance posterior required to vouch for an actor's identity at full grade;
/// identifications in `[TAU_THIN_ID, TAU_CLEAR_ID)` remain honestly sayable as `ThinIdentification`.
pub const TAU_CLEAR_ID: f32 = 0.70;
pub const TAU_THIN_ID: f32 = 0.34;
pub const TAU_MOL_VOICE_ID: f32 = 0.52;

/// Closed finite set of public deduction rules over a resident's own percept prefix.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DeductionRule {
    /// Observed an object closed/intact at `earlier_seq` and open/broken at `later_seq`:
    /// licenses an impersonal (`subject: None`) `Perfective` state-change claim (`сунду́к откры́ли`,
    /// `печа́ть слома́ли`) without licensing any unseen perpetrator's name!
    StateChangeBetween {
        earlier_seq: PerceptSeq,
        later_seq: PerceptSeq,
        object_kind: &'static str,
    },
    /// Observed a seal impression under a loupe at `seal_seq` whose resolved `DieMarkId` differs
    /// from an official reference die mark observed at `reference_seq` (or whose cord is nicked):
    /// licenses `печа́ть слома́ли` (and dubitative `сума́ я́кобы запеча́тана`).
    TamperedSeal {
        seal_seq: PerceptSeq,
        reference_seq: Option<PerceptSeq>,
    },
    /// Combines a valid `StateChangeBetween` with visual observation of a single known resident
    /// alone with the object across the window (`clarity >= TAU_CLEAR_ID`).
    ExclusiveAccess {
        earlier_seq: PerceptSeq,
        later_seq: PerceptSeq,
        lone_witness_seq: PerceptSeq,
        suspect: &'static str,
        object_kind: &'static str,
    },
}

/// Local epistemic warrant supplied by a resident controller for an honest utterance.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EvidenceTerm {
    /// Direct sensory perception at `seq` in `log_prefix`.
    Eyewitness { seq: PerceptSeq },
    /// Prior spoken assertion perceived at `seq` in `log_prefix` with posterior `>= TAU_HEAR`.
    Testified { seq: PerceptSeq },
    /// Closed deduction over percepts in `log_prefix`.
    Deduced { rule: DeductionRule },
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LieMotive {
    SelfProtection,
    FrameRival,
    ConcealDefaultedPledge,
    ProtectAccomplice,
    GossipEmbellishment,
}

/// Closed typed distortion anchored to a locally known episode.
#[derive(Clone, PartialEq, Eq, Debug)]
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

#[derive(Clone, PartialEq, Eq, Debug)]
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

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum UtteranceMode {
    Honest(EvidenceTerm),
    Lie(LieSpec),
    /// Non-assertoric speech act (`Ask`, `Accept`, `Refuse`, `Evade`, `Pledge`).
    NonAssertoric,
    /// Oral performance of a previously heard verse lattice or read inscription at `source_seq`.
    Recite { source_seq: PerceptSeq },
}

#[derive(Clone, PartialEq, Debug)]
pub struct UtteranceProposal {
    pub stress_marked_russian: String,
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

pub struct EpistemicAuditor;

impl EpistemicAuditor {
    /// Pure local epistemic gate over `log_prefix` and `memory` (zero access to `World` or `SealedPercept`).
    pub fn verify_utterance(
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        lexicon: &RussianLexicon,
        speaker_dialect: DialectProfile,
        proposal: &UtteranceProposal,
    ) -> Result<AuthorizedUtterance, AuditRefusal> {
        let lattice = synthesize_russian_lattice(
            &proposal.stress_marked_russian,
            speaker_dialect,
            proposal.contour,
            26.0,
        );
        let dist = lexicon.parse_distribution(&lattice, 6);

        match &proposal.mode {
            UtteranceMode::Recite { source_seq } => {
                Self::verify_recite(log_prefix, lexicon, speaker_dialect, *source_seq, lattice, &dist.hypotheses)
            }
            UtteranceMode::NonAssertoric => {
                let top = dist
                    .hypotheses
                    .first()
                    .ok_or(AuditRefusal::EmptyOrUnparseableUtterance)?;
                match &top.act {
                    ParsedSpeechAct::Ask { kind, focus } => {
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
                        Ok(AuthorizedUtterance {
                            lattice,
                            primary_act: Some(top.act.clone()),
                            grade: AuditGrade::Sufficient,
                        })
                    }
                    ParsedSpeechAct::Pledge { object, place, .. } => {
                        if let Some(LexicalEntity::ObjectKind(obj)) = object {
                            if !Self::object_known(log_prefix, lexicon, obj) {
                                return Err(AuditRefusal::OutsideEpistemicCone(obj));
                            }
                        }
                        if let Some(LexicalEntity::PlaceKind(pl)) = place {
                            if !memory.is_known_place(pl) && !Self::place_seen(log_prefix, pl) {
                                return Err(AuditRefusal::OutsideEpistemicCone(pl));
                            }
                        }
                        Ok(AuthorizedUtterance {
                            lattice,
                            primary_act: Some(top.act.clone()),
                            grade: AuditGrade::Sufficient,
                        })
                    }
                    ParsedSpeechAct::Accept | ParsedSpeechAct::Refuse | ParsedSpeechAct::Evade => {
                        Ok(AuthorizedUtterance {
                            lattice,
                            primary_act: Some(top.act.clone()),
                            grade: AuditGrade::Sufficient,
                        })
                    }
                    ParsedSpeechAct::Assert { .. } => Err(AuditRefusal::SpeechActMismatchWithMode),
                }
            }
            UtteranceMode::Honest(evidence) => {
                let top = dist
                    .hypotheses
                    .first()
                    .ok_or(AuditRefusal::EmptyOrUnparseableUtterance)?;
                let ParsedSpeechAct::Assert {
                    proposition,
                    source_kind,
                    stance,
                    ..
                } = &top.act
                else {
                    return Err(AuditRefusal::SpeechActMismatchWithMode);
                };

                Self::check_referent_closure(log_prefix, memory, lexicon, proposition)?;
                let grade = Self::verify_honest_assertion(
                    log_prefix,
                    memory,
                    lexicon,
                    proposition,
                    *source_kind,
                    *stance,
                    evidence,
                )?;
                Ok(AuthorizedUtterance {
                    lattice,
                    primary_act: Some(top.act.clone()),
                    grade,
                })
            }
            UtteranceMode::Lie(lie_spec) => {
                let top = dist
                    .hypotheses
                    .first()
                    .ok_or(AuditRefusal::EmptyOrUnparseableUtterance)?;
                let ParsedSpeechAct::Assert {
                    proposition,
                    source_kind,
                    ..
                } = &top.act
                else {
                    return Err(AuditRefusal::SpeechActMismatchWithMode);
                };

                Self::check_referent_closure(log_prefix, memory, lexicon, proposition)?;
                Self::check_referent_closure(log_prefix, memory, lexicon, &lie_spec.base_claim)?;

                let record = Self::verify_lie_edit(
                    log_prefix,
                    memory,
                    lexicon,
                    proposition,
                    *source_kind,
                    lie_spec,
                )?;
                Ok(AuthorizedUtterance {
                    lattice,
                    primary_act: Some(top.act.clone()),
                    grade: AuditGrade::LoggedLie(record),
                })
            }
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
            let new_seq = Self::primary_seq_of_evidence(new_evidence);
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
                    if Self::has_dubious_surface_seal(percept, memory) {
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
            (EvidentialSource::Direct, EvidenceTerm::Deduced { rule }) => {
                Self::verify_deduction(log_prefix, memory, prop, rule)
            }
            (
                EvidentialSource::NamedReport(_) | EvidentialSource::AnonymousReport,
                EvidenceTerm::Testified { .. },
            ) => Self::verify_testimony_backing(
                log_prefix,
                memory,
                lexicon,
                prop,
                source_kind,
                evidence,
            ),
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
            let saw_seal = objects.iter().any(|o| {
                if prop.polarity {
                    matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }))
                } else {
                    matches!(o.seal, Some(ObservedSealCue::Unsealed))
                        || o.broken_remnant_mark.is_some()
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

        let mut grade = AuditGrade::Sufficient;
        if let Some(LexicalEntity::PersonName(want_name)) = prop.subject {
            let cue_idx = actor_cue_index.unwrap_or(0);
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
        log_prefix: &[InhabitantPercept],
        memory: &PrivateMemory,
        prop: &ClaimProposition,
        rule: &DeductionRule,
    ) -> Result<AuditGrade, AuditRefusal> {
        match rule {
            DeductionRule::StateChangeBetween {
                earlier_seq,
                later_seq,
                object_kind,
            } => {
                if earlier_seq.0 >= later_seq.0 {
                    return Err(AuditRefusal::InvalidDeduction(
                        "earlier_seq must precede later_seq",
                    ));
                }
                if prop.subject.is_some() {
                    return Err(AuditRefusal::InvalidDeduction(
                        "endpoint state change cannot name an unseen perpetrator",
                    ));
                }
                let p_early = log_prefix
                    .get(earlier_seq.0 as usize)
                    .ok_or(AuditRefusal::PerceptOutOfBounds(*earlier_seq))?;
                let p_late = log_prefix
                    .get(later_seq.0 as usize)
                    .ok_or(AuditRefusal::PerceptOutOfBounds(*later_seq))?;

                if Self::observed_closed_to_open(p_early, p_late, object_kind)
                    && prop.predicate == ActionPredicate::Open
                    && prop.polarity
                {
                    return Ok(AuditGrade::Sufficient);
                }
                if Self::observed_sealed_to_broken(p_early, p_late, object_kind)
                    && prop.predicate == ActionPredicate::BreakSeal
                    && prop.polarity
                {
                    return Ok(AuditGrade::Sufficient);
                }
                Err(AuditRefusal::InvalidDeduction(
                    "percept pair does not entail claimed state transition",
                ))
            }
            DeductionRule::TamperedSeal {
                seal_seq,
                reference_seq,
            } => {
                if prop.subject.is_some()
                    || prop.predicate != ActionPredicate::BreakSeal
                    || !prop.polarity
                {
                    return Err(AuditRefusal::InvalidDeduction(
                        "TamperedSeal only licenses impersonal BreakSeal",
                    ));
                }
                let p_seal = log_prefix
                    .get(seal_seq.0 as usize)
                    .ok_or(AuditRefusal::PerceptOutOfBounds(*seal_seq))?;
                if Self::has_dubious_surface_seal(p_seal, memory) {
                    return Ok(AuditGrade::Sufficient);
                }
                if let Some(ref_s) = reference_seq {
                    let p_ref = log_prefix
                        .get(ref_s.0 as usize)
                        .ok_or(AuditRefusal::PerceptOutOfBounds(*ref_s))?;
                    if Self::seal_marks_conflict(p_seal, p_ref) {
                        return Ok(AuditGrade::Sufficient);
                    }
                }
                Err(AuditRefusal::InvalidDeduction(
                    "no physical seal conflict observed",
                ))
            }
            DeductionRule::ExclusiveAccess {
                earlier_seq,
                later_seq,
                lone_witness_seq,
                suspect,
                object_kind,
            } => {
                if !(earlier_seq.0 <= lone_witness_seq.0 && lone_witness_seq.0 <= later_seq.0) {
                    return Err(AuditRefusal::InvalidDeduction(
                        "lone_witness_seq outside state-change interval",
                    ));
                }
                let mut anon_prop = prop.clone();
                anon_prop.subject = None;
                Self::verify_deduction(
                    log_prefix,
                    memory,
                    &anon_prop,
                    &DeductionRule::StateChangeBetween {
                        earlier_seq: *earlier_seq,
                        later_seq: *later_seq,
                        object_kind,
                    },
                )?;
                let p_lone = log_prefix
                    .get(lone_witness_seq.0 as usize)
                    .ok_or(AuditRefusal::PerceptOutOfBounds(*lone_witness_seq))?;
                if let PerceptObservation::Visual { actors, .. } = &p_lone.observation {
                    if actors.len() == 1 {
                        let prob = memory.candidate_prob(
                            MentionId {
                                seq: *lone_witness_seq,
                                cue_index: 0,
                            },
                            suspect,
                        );
                        if prop.subject == Some(LexicalEntity::PersonName(suspect))
                            && prob >= TAU_CLEAR_ID
                        {
                            return Ok(AuditGrade::Sufficient);
                        }
                    }
                }
                Err(AuditRefusal::InvalidDeduction(
                    "ExclusiveAccess requires a single clearly identified occupant",
                ))
            }
        }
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

        let dist = lexicon.parse_distribution(lattice, 6);
        let mut saw_matching_question = false;
        let mut matched_mass = 0.0f32;
        let mut heard_named_source: Option<&'static str> = None;
        let mut heard_direct_from_speaker = false;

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
                    let aspect_ok = match (h_prop.aspect, prop.aspect) {
                        (VerbalAspect::Perfective, _) => true,
                        (VerbalAspect::Imperfective, VerbalAspect::Imperfective) => true,
                        (VerbalAspect::Imperfective, VerbalAspect::Perfective) => false,
                    };
                    if h_prop.predicate == prop.predicate
                        && h_prop.polarity == prop.polarity
                        && h_prop.subject == prop.subject
                        && (prop.object.is_none() || h_prop.object == prop.object)
                        && aspect_ok
                    {
                        matched_mass += h.posterior;
                        match h_src {
                            EvidentialSource::Direct => heard_direct_from_speaker = true,
                            EvidentialSource::NamedReport(sp) => heard_named_source = Some(*sp),
                            EvidentialSource::AnonymousReport => {}
                        }
                    }
                }
                _ => {}
            }
        }

        if matched_mass < TAU_HEAR {
            if saw_matching_question {
                return Err(AuditRefusal::QuestionCannotLicenseTestimony(*seq));
            }
            return Err(AuditRefusal::InsufficientTestimonyMass {
                seq: *seq,
                found_milli: (matched_mass * 1000.0) as u32,
                required_milli: (TAU_HEAR * 1000.0) as u32,
            });
        }

        if let EvidentialSource::NamedReport(claimed_speaker) = source_kind {
            let speaker_prob = memory.candidate_prob(
                MentionId {
                    seq: *seq,
                    cue_index: 0,
                },
                claimed_speaker,
            );
            let direct_speaker_ok = heard_direct_from_speaker && speaker_prob >= TAU_MOL_VOICE_ID;
            let chain_named_ok = heard_named_source == Some(claimed_speaker);
            if !direct_speaker_ok && !chain_named_ok {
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
                if spoken.subject != base.subject
                    || spoken.predicate != base.predicate
                    || spoken.object != base.object
                    || spoken.polarity == base.polarity
                {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                }
            }
            LieEdit::PromoteAttemptToComplete => {
                let Some(anchor) = &lie_spec.anchor else {
                    return Err(AuditRefusal::InvalidLieAnchorOrEdit);
                };
                if base.aspect != VerbalAspect::Imperfective
                    || spoken.aspect != VerbalAspect::Perfective
                    || spoken.predicate != base.predicate
                    || spoken.subject != base.subject
                    || spoken.object != base.object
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
                if spoken.subject != Some(LexicalEntity::PersonName(replacement_subject))
                    || spoken.predicate != base.predicate
                    || spoken.object != base.object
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
            EvidenceTerm::Deduced { rule } => {
                Self::verify_deduction(log_prefix, memory, base, rule).map(|_| ())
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

        let src_dist = lexicon.parse_distribution(&ref_lattice, 6);
        for h in emitted_hyps {
            if h.posterior >= TAU_HEAR {
                if let ParsedSpeechAct::Assert { proposition, .. } = &h.act {
                    let already_in_source = src_dist.hypotheses.iter().any(|sh| {
                        sh.posterior >= 0.15
                            && matches!(&sh.act, ParsedSpeechAct::Assert { proposition: sp, .. } if sp == proposition)
                    });
                    if !already_in_source {
                        return Err(AuditRefusal::UnauthorizedClaimSmuggledInVerse);
                    }
                }
            }
        }

        Ok(AuthorizedUtterance {
            lattice: emitted_lattice,
            primary_act: None,
            grade: AuditGrade::Sufficient,
        })
    }

    fn primary_seq_of_evidence(ev: &EvidenceTerm) -> PerceptSeq {
        match ev {
            EvidenceTerm::Eyewitness { seq }
            | EvidenceTerm::Testified { seq }
            | EvidenceTerm::DubiousSurfaceFacet { seq } => *seq,
            EvidenceTerm::Deduced { rule } => match rule {
                DeductionRule::StateChangeBetween { later_seq, .. } => *later_seq,
                DeductionRule::TamperedSeal { seal_seq, .. } => *seal_seq,
                DeductionRule::ExclusiveAccess { later_seq, .. } => *later_seq,
            },
            EvidenceTerm::Discovery { new_evidence, .. } => {
                Self::primary_seq_of_evidence(new_evidence)
            }
        }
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

    fn has_dubious_surface_seal(percept: &InhabitantPercept, memory: &PrivateMemory) -> bool {
        let PerceptObservation::Visual { objects, .. } = &percept.observation else {
            return false;
        };
        objects.iter().any(|o| {
            let intact = matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }));
            let nicked = o.cord_nicked == Some(true);
            let mark_mismatch = match (o.seal, memory.known_official_seal_mark()) {
                (Some(ObservedSealCue::IntactWax { resolved_mark: Some(m) }), Some(official)) => {
                    m != official
                }
                _ => false,
            };
            intact && (nicked || mark_mismatch)
        })
    }

    fn seal_marks_conflict(p_a: &InhabitantPercept, p_b: &InhabitantPercept) -> bool {
        let mark_of = |p: &InhabitantPercept| -> Option<crate::ledger::DieMarkId> {
            if let PerceptObservation::Visual { objects, .. } = &p.observation {
                objects.iter().find_map(|o| match o.seal {
                    Some(ObservedSealCue::IntactWax {
                        resolved_mark: Some(m),
                    }) => Some(m),
                    _ => None,
                })
            } else {
                None
            }
        };
        match (mark_of(p_a), mark_of(p_b)) {
            (Some(m1), Some(m2)) => m1 != m2,
            _ => false,
        }
    }

    fn observed_closed_to_open(
        p_early: &InhabitantPercept,
        p_late: &InhabitantPercept,
        kind: &str,
    ) -> bool {
        let closed_before =
            if let PerceptObservation::Visual { objects, .. } = &p_early.observation {
                objects
                    .iter()
                    .any(|o| o.apparent_kind == kind && o.mouth_open == Some(false))
            } else {
                false
            };
        let open_after = if let PerceptObservation::Visual { objects, .. } = &p_late.observation {
            objects
                .iter()
                .any(|o| o.apparent_kind == kind && o.mouth_open == Some(true))
        } else {
            false
        };
        closed_before && open_after
    }

    fn observed_sealed_to_broken(
        p_early: &InhabitantPercept,
        p_late: &InhabitantPercept,
        kind: &str,
    ) -> bool {
        let intact_before =
            if let PerceptObservation::Visual { objects, .. } = &p_early.observation {
                objects.iter().any(|o| {
                    o.apparent_kind == kind
                        && matches!(o.seal, Some(ObservedSealCue::IntactWax { .. }))
                })
            } else {
                false
            };
        let broken_after = if let PerceptObservation::Visual { objects, .. } = &p_late.observation {
            objects.iter().any(|o| {
                (o.apparent_kind == kind && matches!(o.seal, Some(ObservedSealCue::Unsealed)))
                    || o.broken_remnant_mark.is_some()
            })
        } else {
            false
        };
        intact_before && broken_after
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
                    o.apparent_kind == want || (want == "печать" && o.seal.is_some())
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
                let d = lexicon.parse_distribution(lattice, 4);
                d.hypotheses.iter().any(|h| {
                    h.posterior >= 0.15
                        && match &h.act {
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

    fn person_mentioned_in_log(log_prefix: &[InhabitantPercept], lexicon: &RussianLexicon, want: &str) -> bool {
        log_prefix.iter().any(|p| match &p.observation {
            PerceptObservation::Visual { actors, .. } => {
                actors.iter().any(|a| a.recognized_name == Some(want))
            }
            PerceptObservation::Speech { lattice, .. } => {

                lexicon.parse_distribution(lattice, 6).hypotheses.iter().filter(|h| {
                    match &h.act {
                        ParsedSpeechAct::Assert { proposition: p, .. } | ParsedSpeechAct::Ask { focus: Some(p), .. } =>
                            [&p.subject, &p.object].iter().any(|e| matches!(e.as_ref(), Some(LexicalEntity::PersonName(n)) if *n == want)),
                        _ => false,
                    }
                }).map(|h| h.posterior).sum::<f32>() >= TAU_HEAR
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
                let d = lexicon.parse_distribution(lattice, 4);
                d.hypotheses.iter().any(|h| {
                    h.posterior >= 0.18
                        && matches!(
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
                    let d = lexicon.parse_distribution(lattice, 4);
                    if d.hypotheses.iter().any(|h| match &h.act {
                        ParsedSpeechAct::Assert {
                            proposition: hp, ..
                        } => h.posterior >= 0.20 && hp.predicate == prop.predicate,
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
        let mem = PrivateMemory::from_percepts_with_context(
            &log,
            priors,
            vec!["контора"],
            None,
        );

        // 1. Honest Imperfective «Ники́та открыва́л сунду́к» -> admitted!
        let ok_impf = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::NorthernOkanje,
            &UtteranceProposal {
                stress_marked_russian: "Ники́та открыва́л сунду́к".to_string(),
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
            &UtteranceProposal {
                stress_marked_russian: "Ники́та откры́л сунду́к".to_string(),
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
            &UtteranceProposal {
                stress_marked_russian: "Ники́та не откры́л сунду́к".to_string(),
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
            &UtteranceProposal {
                stress_marked_russian: "Ники́та не открыва́л сунду́к".to_string(),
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
        let mem = PrivateMemory::from_percepts_with_context(
            &log,
            priors,
            vec!["контора", "лавка"],
            None,
        );

        // Hearing ИК-3 polar question CANNOT license `мол` testimony!
        let from_question = EpistemicAuditor::verify_utterance(
            &log,
            &mem,
            &lex,
            DialectProfile::MoscowStandard,
            &UtteranceProposal {
                stress_marked_russian: "Со́фья мол Фёдор откры́л сунду́к".to_string(),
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
            &UtteranceProposal {
                stress_marked_russian: "Пётр мол Фёдор снял печа́ть".to_string(),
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
            &UtteranceProposal {
                stress_marked_russian: "Фёдор снял печа́ть".to_string(),
                contour: IntonationContour::Ik1Declarative,
                mode: UtteranceMode::Honest(EvidenceTerm::Testified { seq: PerceptSeq(1) }),
            },
        );
        assert_eq!(escalated, Err(AuditRefusal::UnloggedHearsayEscalation));
    }
}
