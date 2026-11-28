//! Construct witnesses by searching the speaker's cut. A policy supplies a proposition,
//! never a percept number. The world still audits the realized utterance at commit.
use crate::epistemic::*;
use crate::percept::*;
use crate::phoneme::IntonationContour;
use crate::russian::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum AdmissibleAlternative {
    Honest {
        claim: ClaimProposition,
        source: EvidentialSource,
        stance: EpistemicStance,
        warrant: EvidenceTerm,
    },
    Evade,
    Deliberate {
        claim: ClaimProposition,
        spec: LieSpec,
    },
}

impl AdmissibleAlternative {
    pub fn proposal(&self, lex: &RussianLexicon) -> Option<UtteranceProposal> {
        let (words, mode) = match self {
            Self::Honest {
                claim,
                source,
                stance,
                warrant,
            } => {
                let mut words = Vec::new();
                match source {
                    EvidentialSource::Direct => {}
                    EvidentialSource::NamedReport(n) => {
                        words.push(lex.name_word(n)?);
                        words.push("мол");
                    }
                    EvidentialSource::AnonymousReport => words.push("говоря́т"),
                }
                match stance {
                    EpistemicStance::Vouch => {}
                    EpistemicStance::Dubitative => words.push("я́кобы"),
                    EpistemicStance::Mirative => words.push("ока́зывается"),
                }
                let body = lex.claim_words(claim)?;
                words.push(&body);
                (words.join(" "), UtteranceMode::Honest(warrant.clone()))
            }
            Self::Evade => ("не зна́ю".into(), UtteranceMode::NonAssertoric),
            Self::Deliberate { claim, spec } => {
                (lex.claim_words(claim)?, UtteranceMode::Lie(spec.clone()))
            }
        };
        Some(UtteranceProposal {
            stress_marked_russian: words,
            contour: IntonationContour::Ik1Declarative,
            mode,
        })
    }
}

pub(crate) fn episode(
    predicate: ActionPredicate,
    object: &'static str,
    actor: Option<&'static str>,
) -> ClaimProposition {
    ClaimProposition {
        predicate,
        object: Some(LexicalEntity::ObjectKind(object)),
        subject: actor.map(LexicalEntity::PersonName),
        aspect: VerbalAspect::Perfective,
        polarity: true,
        instrument: None,
        place: None,
    }
}

struct Search<'a> {
    log: &'a [InhabitantPercept],
    memory: &'a PrivateMemory,
    lex: &'a RussianLexicon,
    desired: &'a ClaimProposition,
    closure: BTreeMap<ClaimProposition, bool>,
    answers: Vec<(u8, AdmissibleAlternative)>,
}

impl Search<'_> {
    fn offer(
        &mut self,
        rank: u8,
        claim: &ClaimProposition,
        source: EvidentialSource,
        stance: EpistemicStance,
        warrant: EvidenceTerm,
    ) {
        if matches!(source,EvidentialSource::NamedReport(name) if self.lex.name_word(name).is_none())
        {
            return;
        }
        let supported_refs = self.closure.entry(claim.clone()).or_insert_with(|| {
            self.lex.claim_words(claim).is_some()
                && EpistemicAuditor::check_referent_closure(self.log, self.memory, self.lex, claim)
                    .is_ok()
        });
        if *supported_refs
            && EpistemicAuditor::verify_honest_assertion(
                self.log,
                self.memory,
                self.lex,
                claim,
                source,
                stance,
                &warrant,
            )
            .is_ok()
        {
            let rank = rank
                + if self.desired.subject.is_some() && claim.subject.is_none() {
                    32
                } else {
                    0
                };
            self.answers.push((
                rank,
                AdmissibleAlternative::Honest {
                    claim: claim.clone(),
                    source,
                    stance,
                    warrant,
                },
            ));
        }
    }

    fn witness(&mut self, claim: &ClaimProposition, seq: PerceptSeq, rank: u8) {
        use {EpistemicStance::Vouch, EvidentialSource::Direct};
        let warrant = EvidenceTerm::Eyewitness { seq };
        self.offer(rank, claim, Direct, Vouch, warrant.clone());
        let observed_attempt = matches!(
            self.log[seq.0 as usize].observation,
            PerceptObservation::Visual {
                transition: VisualTransitionKind::AttemptedOrOngoing { .. },
                ..
            }
        );
        if self.memory.protect_self.is_none()
            || claim.subject != self.memory.protect_self.map(LexicalEntity::PersonName)
        {
            return;
        }
        // Completion also witnessed the activity. A speaker challenged about the
        // activity can deny that very assertion, even if the result was visible.
        let mut base = ClaimProposition {
            polarity: true,
            ..claim.clone()
        };
        if observed_attempt {
            base.aspect = VerbalAspect::Imperfective;
        }
        self.distort(&base, &warrant, observed_attempt);
        if !observed_attempt {
            base.aspect = match base.aspect {
                VerbalAspect::Perfective => VerbalAspect::Imperfective,
                VerbalAspect::Imperfective => VerbalAspect::Perfective,
            };
            self.distort(&base, &warrant, false);
        }
    }

    fn distort(
        &mut self,
        claim: &ClaimProposition,
        warrant: &EvidenceTerm,
        observed_attempt: bool,
    ) {
        use EvidentialSource::Direct;
        let mut edits = vec![(
            LieEdit::FlipPolarity,
            ClaimProposition {
                polarity: false,
                ..claim.clone()
            },
        )];
        if observed_attempt {
            edits.push((
                LieEdit::PromoteAttemptToComplete,
                ClaimProposition {
                    aspect: VerbalAspect::Perfective,
                    ..claim.clone()
                },
            ));
        }
        for prior in &self.memory.priors {
            if Some(prior.name) != self.memory.protect_self {
                edits.push((
                    LieEdit::SwapParticipant {
                        replacement_subject: prior.name,
                    },
                    ClaimProposition {
                        subject: Some(LexicalEntity::PersonName(prior.name)),
                        ..claim.clone()
                    },
                ));
            }
        }
        for (edit, spoken) in edits {
            let spec = LieSpec {
                anchor: Some(warrant.clone()),
                base_claim: claim.clone(),
                edit,
                motive: LieMotive::SelfProtection,
            };
            if self.lex.claim_words(&spoken).is_some()
                && EpistemicAuditor::verify_lie_edit(
                    self.log,
                    self.memory,
                    self.lex,
                    &spoken,
                    Direct,
                    &spec,
                )
                .is_ok()
            {
                self.answers.push((
                    100,
                    AdmissibleAlternative::Deliberate {
                        claim: spoken,
                        spec,
                    },
                ));
            }
        }
    }
}

#[derive(Default)]
struct Clues {
    before: Vec<(PerceptSeq, &'static str)>,
    contrary: Vec<PerceptSeq>,
    reports: Vec<(PerceptSeq, ClaimProposition, EvidentialSource)>,
    reference_marks: Vec<(PerceptSeq, crate::ledger::DieMarkId)>,
}

impl Search<'_> {
    fn hear(
        &mut self,
        seq: PerceptSeq,
        lattice: &crate::phoneme::PhonemeLattice,
        index: &mut Clues,
    ) {
        use EvidentialSource::*;
        let dist = self.lex.parse_distribution(lattice, 6);
        let mut readings = BTreeMap::<ClaimProposition, BTreeMap<EvidentialSource, f32>>::new();
        for h in dist.hypotheses {
            let ParsedSpeechAct::Assert {
                proposition: p,
                source_kind,
                ..
            } = h.act
            else {
                continue;
            };
            if p.predicate != self.desired.predicate
                || (self.desired.object.is_some() && p.object != self.desired.object)
                || (p.subject != self.desired.subject && p.subject.is_some())
            {
                continue;
            }
            let mut candidate = ClaimProposition {
                polarity: p.polarity,
                subject: p.subject,
                ..self.desired.clone()
            };
            if p.aspect == VerbalAspect::Imperfective {
                candidate.aspect = p.aspect;
            }
            if candidate.place != p.place {
                candidate.place = None;
            }
            if candidate.instrument != p.instrument {
                candidate.instrument = None;
            }
            *readings
                .entry(candidate)
                .or_default()
                .entry(source_kind)
                .or_default() += h.posterior;
        }
        for (candidate, sources) in readings {
            if sources.values().sum::<f32>() < TAU_HEAR {
                continue;
            }
            if candidate.polarity != self.desired.polarity {
                if candidate.subject == self.desired.subject {
                    index.contrary.push(seq);
                }
                continue;
            }
            let mut names = std::collections::BTreeSet::new();
            for (source, mass) in sources {
                if mass < TAU_HEAR {
                    continue;
                }
                match source {
                    Direct => {
                        if let Some(track) =
                            self.memory.tracks.get(&MentionId { seq, cue_index: 0 })
                        {
                            let (name, prob) = track.best_candidate();
                            if prob >= TAU_MOL_VOICE_ID && name != UNKNOWN_CANDIDATE_NAME {
                                names.insert(name);
                            }
                        }
                    }
                    NamedReport(name) => {
                        names.insert(name);
                    }
                    AnonymousReport => {}
                }
            }
            if names.is_empty() {
                index.reports.push((seq, candidate, AnonymousReport));
            } else {
                for name in names {
                    index
                        .reports
                        .push((seq, candidate.clone(), NamedReport(name)));
                }
            }
        }
    }
    fn action(
        &mut self,
        seq: PerceptSeq,
        transition: &VisualTransitionKind,
        actor_cue_index: Option<u16>,
        index: &mut Clues,
    ) {
        use VisualTransitionKind::*;
        use {ActionPredicate::BreakSeal, EpistemicStance::*, EvidentialSource::Direct};
        let target = match transition {
            CompletedAction {
                predicate,
                target_kind,
                ..
            }
            | AttemptedOrOngoing {
                predicate,
                target_kind,
            } if *predicate == self.desired.predicate => Some(*target_kind),
            _ => None,
        };
        if target.is_some_and(|kind| {
            self.desired.object.is_none()
                || self.desired.object == Some(LexicalEntity::ObjectKind(kind))
        }) {
            let mut claim = self.desired.clone();
            // PlaceCue identifies the observer's room, not the room across the doorway.
            claim.place = None;
            if !matches!(transition, CompletedAction { instrument_kind: Some(k), .. } if claim.instrument == Some(LexicalEntity::ObjectKind(k)))
            {
                claim.instrument = None;
            }
            let named = match claim.subject {
                Some(LexicalEntity::PersonName(n)) => actor_cue_index.is_some_and(|i| {
                    self.memory
                        .candidate_prob(MentionId { seq, cue_index: i }, n)
                        >= TAU_THIN_ID
                }),
                None => true,
                _ => false,
            };
            if !named {
                claim.subject = None;
            }
            let rank = if named { 0 } else { 8 };
            let attempt = matches!(transition, AttemptedOrOngoing { .. });
            if !attempt && !claim.polarity && named {
                index.contrary.push(seq);
            }
            if attempt && claim.aspect == VerbalAspect::Perfective && claim.polarity {
                if named {
                    index.contrary.push(seq);
                }
                claim.aspect = VerbalAspect::Imperfective;
                self.witness(&claim, seq, rank + 1);
                claim.aspect = VerbalAspect::Perfective;
                claim.polarity = false;
                self.offer(
                    rank + 2,
                    &claim,
                    Direct,
                    Vouch,
                    EvidenceTerm::Eyewitness { seq },
                );
            } else {
                self.witness(&claim, seq, rank);
                if !attempt && claim.polarity {
                    for &(prior, kind) in &index.before {
                        if claim.object == Some(LexicalEntity::ObjectKind(kind))
                            || (claim.predicate == BreakSeal
                                && self.memory.mirative_discovery_for(kind) == Some((prior, seq)))
                        {
                            self.offer(
                                rank + 1,
                                &claim,
                                Direct,
                                Mirative,
                                EvidenceTerm::Discovery {
                                    prior_seq: prior,
                                    new_evidence: Box::new(EvidenceTerm::Eyewitness { seq }),
                                },
                            );
                        }
                    }
                }
            }
        }
    }
    fn facets(&mut self, seq: PerceptSeq, objects: &[ObjectFacetCue], index: &mut Clues) {
        use {ActionPredicate::*, EpistemicStance::*, EvidentialSource::Direct};
        for obj in objects {
            let is_target =
                self.desired.object == Some(LexicalEntity::ObjectKind(obj.apparent_kind));
            let seal_target = self.desired.predicate == BreakSeal
                && self.desired.object == Some(LexicalEntity::ObjectKind("печать"))
                && obj.mouth_open.is_some();
            if !is_target && !seal_target {
                continue;
            }
            let mut impersonal = self.desired.clone();
            impersonal.subject = None;
            impersonal.instrument = None;
            impersonal.place = None;
            let intact = matches!(obj.seal, Some(ObservedSealCue::IntactWax { .. }));
            let dubious = intact
                && (obj.cord_nicked == Some(true)
                    || matches!(obj.seal,Some(ObservedSealCue::IntactWax{resolved_mark:Some(m)}) if self.memory.official_seal_mark.is_some_and(|v| v != m)));
            if is_target && impersonal.predicate == SealIntact {
                if intact && !dubious {
                    index.before.push((seq, obj.apparent_kind));
                }
                if !intact && !impersonal.polarity && obj.seal.is_some() {
                    for &(prior, k) in &index.before {
                        if k == obj.apparent_kind && prior < seq {
                            self.offer(
                                0,
                                &impersonal,
                                Direct,
                                Mirative,
                                EvidenceTerm::Discovery {
                                    prior_seq: prior,
                                    new_evidence: Box::new(EvidenceTerm::Eyewitness { seq }),
                                },
                            );
                        }
                    }
                }
                if impersonal.polarity == intact && obj.seal.is_some() {
                    self.offer(
                        1,
                        &impersonal,
                        Direct,
                        Vouch,
                        EvidenceTerm::Eyewitness { seq },
                    );
                    if dubious {
                        self.offer(
                            0,
                            &impersonal,
                            Direct,
                            Dubitative,
                            EvidenceTerm::DubiousSurfaceFacet { seq },
                        );
                    }
                } else if obj.seal.is_some() {
                    index.contrary.push(seq);
                }
            }
            if !impersonal.polarity {
                continue;
            }
            let changes = match impersonal.predicate {
                Open => obj.mouth_open,
                BreakSeal if obj.seal.is_some() => Some(!intact || dubious),
                _ => None,
            };
            match changes {
                Some(false) => index.before.push((seq, obj.apparent_kind)),
                Some(true) => {
                    let tamper = |reference_seq| EvidenceTerm::Deduced {
                        rule: DeductionRule::TamperedSeal {
                            seal_seq: seq,
                            reference_seq,
                        },
                    };
                    if impersonal.predicate == BreakSeal && dubious {
                        self.offer(11, &impersonal, Direct, Vouch, tamper(None));
                    }
                    for &(prior, kind) in &index.before {
                        if kind != obj.apparent_kind || prior == seq {
                            continue;
                        }
                        let rule = DeductionRule::StateChangeBetween {
                            earlier_seq: prior,
                            later_seq: seq,
                            object_kind: kind,
                        };
                        let evidence = EvidenceTerm::Deduced { rule };
                        self.offer(12, &impersonal, Direct, Vouch, evidence.clone());
                        let new_evidence = if impersonal.predicate == BreakSeal && dubious {
                            tamper(None)
                        } else {
                            evidence
                        };
                        let rank = if self.memory.mirative_discovery_for(kind) == Some((prior, seq))
                        {
                            6
                        } else {
                            10
                        };
                        self.offer(
                            rank,
                            &impersonal,
                            Direct,
                            Mirative,
                            EvidenceTerm::Discovery {
                                prior_seq: prior,
                                new_evidence: Box::new(new_evidence),
                            },
                        );
                    }
                }
                None => {}
            }
            if impersonal.predicate == BreakSeal && intact {
                for &(r, mark) in &index.reference_marks {
                    if r != seq
                        && matches!(obj.seal,Some(ObservedSealCue::IntactWax{resolved_mark:Some(m)}) if m != mark)
                    {
                        self.offer(
                            11,
                            &impersonal,
                            Direct,
                            Vouch,
                            EvidenceTerm::Deduced {
                                rule: DeductionRule::TamperedSeal {
                                    seal_seq: seq,
                                    reference_seq: Some(r),
                                },
                            },
                        );
                    }
                }
            }
        }
    }
    fn relay(&mut self, index: &Clues) {
        use {EpistemicStance::*, EvidentialSource::*};
        for (seq, claim, source) in &index.reports {
            let seq = *seq;
            let source = *source;
            let stance = if index.contrary.iter().any(|s| *s != seq) {
                Dubitative
            } else {
                Vouch
            };
            let warrant = EvidenceTerm::Testified { seq };
            self.offer(20, claim, source, stance, warrant.clone());
            if stance == Vouch && claim.polarity {
                for &(prior, kind) in &index.before {
                    if prior < seq && claim.object == Some(LexicalEntity::ObjectKind(kind)) {
                        self.offer(
                            22,
                            claim,
                            source,
                            Mirative,
                            EvidenceTerm::Discovery {
                                prior_seq: prior,
                                new_evidence: Box::new(warrant.clone()),
                            },
                        );
                    }
                }
            }
            if source != AnonymousReport {
                self.offer(21, claim, AnonymousReport, stance, warrant);
            }
        }
    }
}

/// Enumerate exact local warrants, in order of specificity, then source quality. Evasion and
/// conscious distortions occupy separate variants. Conflicting testimony retains its source.
pub fn strongest_admissible_weakening(
    log_prefix: &[InhabitantPercept],
    memory: &PrivateMemory,
    lexicon: &RussianLexicon,
    desired_claim: &ClaimProposition,
) -> Vec<AdmissibleAlternative> {
    use ActionPredicate::*;
    use EpistemicStance::*;
    use EvidentialSource::*;
    let mut search = Search {
        log: log_prefix,
        memory,
        lex: lexicon,
        desired: desired_claim,
        closure: BTreeMap::new(),
        answers: vec![],
    };
    let mut index = Clues::default();
    if desired_claim.predicate == BreakSeal {
        for p in log_prefix {
            if let PerceptObservation::Visual { objects, .. } = &p.observation {
                for o in objects.iter().filter(|o| o.apparent_kind == "печать") {
                    if let Some(ObservedSealCue::IntactWax {
                        resolved_mark: Some(m),
                    }) = o.seal
                    {
                        index.reference_marks.push((p.seq, m));
                    }
                }
            }
        }
    }
    for p in log_prefix {
        let seq = p.seq;
        if desired_claim.predicate == See
            && desired_claim.subject.is_none()
            && matches!(desired_claim.object, Some(LexicalEntity::PersonName(_)))
        {
            search.offer(
                0,
                desired_claim,
                Direct,
                Vouch,
                EvidenceTerm::Eyewitness { seq },
            );
            if desired_claim.place.is_some() {
                search.offer(
                    4,
                    &ClaimProposition {
                        place: None,
                        ..desired_claim.clone()
                    },
                    Direct,
                    Vouch,
                    EvidenceTerm::Eyewitness { seq },
                );
            }
        }
        match &p.observation {
            PerceptObservation::Speech { lattice, .. } => {
                search.hear(seq, lattice, &mut index);
            }
            PerceptObservation::Visual {
                transition,
                objects,
                actor_cue_index,
                ..
            } => {
                search.action(seq, transition, *actor_cue_index, &mut index);
                search.facets(seq, objects, &mut index);
            }
            _ => {}
        }
    }
    search.relay(&index);
    if !search
        .answers
        .iter()
        .any(|(_, a)| matches!(a, AdmissibleAlternative::Honest { .. }))
    {
        search.answers.push((90, AdmissibleAlternative::Evade));
    }
    search.answers.sort_by_key(|(rank, _)| *rank);
    search.answers.into_iter().map(|(_, a)| a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::*;
    use crate::world::{AlterOp, ScheduledInput, WorldVerb};

    #[test]
    fn an_attempt_constructs_two_audited_answers_and_a_separate_anchored_lie() {
        let mut w = build_berezovka_world();
        w.commit(ScheduledInput::ResidentAction {
            tick_ms: 10,
            actor: RES_NIKITA,
            verb: WorldVerb::Alter {
                target: Some(THING_SUNDUK),
                op: AlterOp::OpenContainer,
            },
        })
        .unwrap();
        let log = w.visible_percepts(RES_NIKITA);
        let mut mem = w.build_private_memory(RES_NIKITA);
        mem.protect_self = Some("Никита");
        let claim = episode(ActionPredicate::Open, "сундук", Some("Никита"));
        let a = strongest_admissible_weakening(log, &mem, &w.lexicon, &claim);
        assert!(
            matches!(&a[0],AdmissibleAlternative::Honest {claim,..} if claim.aspect == VerbalAspect::Imperfective && claim.polarity)
        );
        assert!(
            matches!(&a[1],AdmissibleAlternative::Honest {claim,..} if claim.aspect == VerbalAspect::Perfective && !claim.polarity)
        );
        assert!(a.iter().any(
            |a| matches!(a,AdmissibleAlternative::Deliberate{spec,..} if spec.anchor.is_some())
        ));
        for alternative in a {
            w.verify_utterance_for_resident(RES_NIKITA, &alternative.proposal(&w.lexicon).unwrap())
                .unwrap();
        }
        let empty = strongest_admissible_weakening(&[], &mem, &w.lexicon, &claim);
        assert_eq!(empty, [AdmissibleAlternative::Evade]);
        assert_eq!(
            w.verify_utterance_for_resident(RES_NIKITA, &empty[0].proposal(&w.lexicon).unwrap())
                .unwrap()
                .primary_act,
            Some(ParsedSpeechAct::Evade)
        );
    }

    fn add(log: &mut Vec<InhabitantPercept>, observation: PerceptObservation) -> PerceptSeq {
        let seq = PerceptSeq(log.len() as u32);
        log.push(InhabitantPercept {
            seq,
            day_part: Some(DayPart::Morning),
            place_cue: PlaceCue {
                archetype: "контора",
                indoor: true,
                light_level: 0.9,
            },
            observation,
        });
        seq
    }
    fn heard(words: &str, identified: bool, contour: IntonationContour) -> PerceptObservation {
        PerceptObservation::Speech {
            lattice: synthesize_russian_lattice(
                words,
                DialectProfile::MoscowStandard,
                contour,
                26.0,
            ),
            co_visible_actor: identified
                .then(|| VisualActorCue::observe("Марфа", "платок", "средний", 1.0, true)),
            voice: VoiceCue {
                register: PitchRegister::HighSoprano,
                spectral_brightness: 150,
                snr_db: 24.0,
                direction: RelativeDirection::SameRoom,
            },
        }
    }
    #[test]
    fn reports_keep_audible_source_and_distance_from_a_conflicting_account() {
        use IntonationContour::*;
        let lex = RussianLexicon::town_default();
        let claim = episode(ActionPredicate::Open, "сундук", Some("Фёдор"));
        for (identified, source) in [
            (true, EvidentialSource::NamedReport("Марфа")),
            (false, EvidentialSource::AnonymousReport),
        ] {
            let mut log = vec![];
            add(
                &mut log,
                heard("Фёдор откры́л сунду́к", identified, Ik3PolarQuestion),
            );
            let memory = PrivateMemory::from_percepts(&log, vec![]);
            assert_eq!(
                strongest_admissible_weakening(&log, &memory, &lex, &claim),
                [AdmissibleAlternative::Evade]
            );
            let seq = add(
                &mut log,
                heard("Фёдор откры́л сунду́к", identified, Ik1Declarative),
            );
            for stance in [EpistemicStance::Vouch, EpistemicStance::Dubitative] {
                let mem = PrivateMemory::from_percepts(&log, vec![]);
                let first = strongest_admissible_weakening(&log, &mem, &lex, &claim).remove(0);
                assert_eq!(
                    first,
                    AdmissibleAlternative::Honest {
                        claim: claim.clone(),
                        source,
                        stance,
                        warrant: EvidenceTerm::Testified { seq }
                    }
                );
                let p = first.proposal(&lex).unwrap();
                EpistemicAuditor::verify_utterance(
                    &log,
                    &mem,
                    &lex,
                    DialectProfile::MoscowStandard,
                    &p,
                )
                .unwrap();
                add(
                    &mut log,
                    heard("Фёдор не откры́л сунду́к", identified, Ik1Declarative),
                );
            }
        }
    }

    fn snapshot(open: bool) -> PerceptObservation {
        PerceptObservation::Visual {
            actors: vec![],
            actor_cue_index: None,
            transition: VisualTransitionKind::StaticPresence,
            objects: vec![ObjectFacetCue {
                apparent_kind: "сундук",
                mouth_open: Some(open),
                seal: None,
                cord_nicked: None,
                broken_remnant_mark: None,
                inscription_text: None,
            }],
        }
    }
    #[test]
    fn two_endpoints_recover_an_impersonal_answer_without_a_suspect() {
        let lex = RussianLexicon::town_default();
        let mut log = vec![];
        let earlier_seq = add(&mut log, snapshot(false));
        let later_seq = add(&mut log, snapshot(true));
        let mem = PrivateMemory::from_percepts(&log, vec![]);
        let claim = episode(ActionPredicate::Open, "сундук", Some("Фёдор"));
        let alternatives = strongest_admissible_weakening(&log, &mem, &lex, &claim);
        assert!(alternatives.iter().all(
            |a| matches!(a,AdmissibleAlternative::Honest{claim,..} if claim.subject.is_none())
        ));
        let rule = DeductionRule::StateChangeBetween {
            earlier_seq,
            later_seq,
            object_kind: "сундук",
        };
        assert!(alternatives.iter().any(|a|matches!(a,AdmissibleAlternative::Honest{warrant:EvidenceTerm::Deduced{rule:r},..} if *r==rule)));
        for a in alternatives {
            EpistemicAuditor::verify_utterance(
                &log,
                &mem,
                &lex,
                DialectProfile::MoscowStandard,
                &a.proposal(&lex).unwrap(),
            )
            .unwrap();
        }
    }
}
