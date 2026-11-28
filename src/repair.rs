//! Construct witnesses by searching the speaker's cut. A policy supplies a proposition,
//! never a percept number. The world still audits the realized utterance at commit.
use crate::epistemic::*;
use crate::percept::*;
use crate::phoneme::IntonationContour;
use crate::russian::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum AdmissibleAlternative {
    Honest { claim: ClaimProposition, source: EvidentialSource, stance: EpistemicStance, warrant: EvidenceTerm },
    Evade,
    Deliberate { claim: ClaimProposition, spec: LieSpec },
}

impl AdmissibleAlternative {
    pub fn proposal(&self, lex: &RussianLexicon) -> Option<UtteranceProposal> {
        let (words, mode) = match self {
            Self::Honest { claim, source, stance, warrant } => {
                let mut words = Vec::new();
                match source {
                    EvidentialSource::Direct => {}
                    EvidentialSource::NamedReport(n) => { words.push(lex.name_word(n)?); words.push("мол"); }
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
            Self::Deliberate { claim, spec } => (lex.claim_words(claim)?, UtteranceMode::Lie(spec.clone())),
        };
        Some(UtteranceProposal { stress_marked_russian: words, contour: IntonationContour::Ik1Declarative, mode })
    }
}

pub(crate) fn episode(predicate: ActionPredicate, object: &'static str, actor: Option<&'static str>) -> ClaimProposition {
    ClaimProposition { predicate, object: Some(LexicalEntity::ObjectKind(object)), subject: actor.map(LexicalEntity::PersonName),
        aspect: VerbalAspect::Perfective, polarity: true, instrument: None, place: None }
}

struct Search<'a> {
    log: &'a [InhabitantPercept],
    memory: &'a PrivateMemory,
    lex: &'a RussianLexicon,
    closure: BTreeMap<ClaimProposition, bool>,
    answers: Vec<(u8, AdmissibleAlternative)>,
}

impl Search<'_> {
    fn offer(&mut self, rank: u8, claim: &ClaimProposition, source: EvidentialSource, stance: EpistemicStance, warrant: EvidenceTerm) {
        let supported_refs = self.closure.entry(claim.clone()).or_insert_with(|| {
            self.lex.claim_words(claim).is_some() && EpistemicAuditor::check_referent_closure(self.log, self.memory, self.lex, claim).is_ok()
        });
        if *supported_refs && EpistemicAuditor::verify_honest_assertion(self.log, self.memory, self.lex, claim, source, stance, &warrant).is_ok() {
            self.answers.push((rank, AdmissibleAlternative::Honest { claim: claim.clone(), source, stance, warrant }));
        }
    }

    fn witness(&mut self, claim: &ClaimProposition, seq: PerceptSeq, rank: u8) {
        use {EpistemicStance::Vouch, EvidentialSource::Direct};
        let warrant = EvidenceTerm::Eyewitness { seq };
        self.offer(rank, claim, Direct, Vouch, warrant.clone());
        if self.memory.protect_self.is_none() || claim.subject != self.memory.protect_self.map(LexicalEntity::PersonName) || !claim.polarity { return; }
        let mut edits = vec![(LieEdit::FlipPolarity, ClaimProposition { polarity: false, ..claim.clone() })];
        if claim.aspect == VerbalAspect::Imperfective {
            edits.push((LieEdit::PromoteAttemptToComplete, ClaimProposition { aspect: VerbalAspect::Perfective, ..claim.clone() }));
        }
        for prior in &self.memory.priors {
            if Some(prior.name) != self.memory.protect_self {
                edits.push((LieEdit::SwapParticipant { replacement_subject: prior.name },
                    ClaimProposition { subject: Some(LexicalEntity::PersonName(prior.name)), ..claim.clone() }));
            }
        }
        for (edit, spoken) in edits {
            let spec = LieSpec { anchor: Some(warrant.clone()), base_claim: claim.clone(), edit, motive: LieMotive::SelfProtection };
            if self.lex.claim_words(&spoken).is_some() && EpistemicAuditor::verify_lie_edit(self.log,self.memory,self.lex,&spoken,Direct,&spec).is_ok() {
                self.answers.push((100, AdmissibleAlternative::Deliberate {claim: spoken, spec}));
            }
        }
    }
}

/// Enumerate exact local warrants, in order of specificity, then source quality. Evasion and
/// conscious distortions occupy separate variants. Conflicting testimony retains its source.
pub fn strongest_admissible_weakening(log_prefix: &[InhabitantPercept], memory: &PrivateMemory, lexicon: &RussianLexicon, desired_claim: &ClaimProposition) -> Vec<AdmissibleAlternative> {
    use ActionPredicate::*;
    use EpistemicStance::*;
    use EvidentialSource::*;
    use VisualTransitionKind::*;
    let mut search = Search { log: log_prefix, memory, lex: lexicon, closure: BTreeMap::new(), answers: vec![] };
    let mut before = Vec::<(PerceptSeq, &'static str)>::new();
    let mut reports = Vec::new();
    let mut reference_marks = Vec::new();
    let mut contrary = Vec::new();
    for p in log_prefix {
        let seq = p.seq;
        match &p.observation {
            PerceptObservation::Speech { lattice, .. } => {
                let dist = lexicon.parse_distribution(lattice, 6);
                let mut sources = BTreeMap::<(ClaimProposition,EvidentialSource), f32>::new();
                for h in dist.hypotheses {
                    if let ParsedSpeechAct::Assert { proposition, source_kind, .. } = h.act {
                        if proposition.predicate == desired_claim.predicate && proposition.object == desired_claim.object && proposition.subject == desired_claim.subject {
                            *sources.entry((proposition,source_kind)).or_default() += h.posterior;
                        }
                    }
                }
                for ((claim, heard_source), mass) in sources {
                    if mass < TAU_HEAR { continue; }
                    if claim.polarity != desired_claim.polarity { contrary.push(seq); continue; }
                    let source = match heard_source {
                        Direct => memory.tracks.get(&MentionId { seq, cue_index: 0 }).and_then(|track| {
                            let (name, mass) = track.best_candidate();
                            (mass >= TAU_MOL_VOICE_ID && name != UNKNOWN_CANDIDATE_NAME).then_some(name)
                        }).map(NamedReport).unwrap_or(AnonymousReport),
                        other => other,
                    };
                    let mut report = desired_claim.clone();
                    if claim.aspect == VerbalAspect::Imperfective { report.aspect = claim.aspect; }
                    if report.place != claim.place { report.place = None; }
                    if report.instrument != claim.instrument { report.instrument = None; }
                    reports.push((seq,report,source));
                }
            }
            PerceptObservation::Visual {transition,objects,actor_cue_index,..} => {
                let target = match transition {
                    CompletedAction { predicate, target_kind, .. } | AttemptedOrOngoing { predicate, target_kind }
                        if *predicate == desired_claim.predicate => Some(*target_kind),
                    _ => None,
                };
                if target.is_some() && (desired_claim.object.is_none() || desired_claim.object == target.map(LexicalEntity::ObjectKind)) {
                    let mut claim = desired_claim.clone();
                    // PlaceCue identifies the observer's room, not the room across the doorway.
                    claim.place = None;
                    if !matches!(transition, CompletedAction { instrument_kind: Some(k), .. } if claim.instrument == Some(LexicalEntity::ObjectKind(k))) { claim.instrument = None; }
                    let named = match claim.subject {
                        Some(LexicalEntity::PersonName(n)) => actor_cue_index.is_some_and(|i| memory.candidate_prob(MentionId{seq,cue_index:i},n) >= TAU_THIN_ID),
                        None => true, _ => false,
                    };
                    if !named { claim.subject = None; }
                    let rank = if named {0} else {8};
                    let attempt = matches!(transition, AttemptedOrOngoing {..});
                    if !attempt && !claim.polarity && named { contrary.push(seq); }
                    if attempt && claim.aspect == VerbalAspect::Perfective && claim.polarity {
                        if named { contrary.push(seq); }
                        claim.aspect = VerbalAspect::Imperfective;
                        search.witness(&claim,seq,rank+1);
                        claim.aspect = VerbalAspect::Perfective;
                        claim.polarity = false;
                        search.offer(rank+2,&claim,Direct,Vouch,EvidenceTerm::Eyewitness {seq});
                    } else {
                        search.witness(&claim,seq,rank);
                    }
                }
                for obj in objects {
                    let is_target = desired_claim.object == Some(LexicalEntity::ObjectKind(obj.apparent_kind));
                    let seal_target = desired_claim.predicate == BreakSeal && desired_claim.object == Some(LexicalEntity::ObjectKind("печать")) && obj.mouth_open.is_some();
                    if obj.apparent_kind == "печать" && matches!(obj.seal,Some(ObservedSealCue::IntactWax{resolved_mark:Some(_)})) { reference_marks.push(seq); }
                    if !is_target && !seal_target { continue; }
                    let mut impersonal = desired_claim.clone();
                    impersonal.subject = None;
                    impersonal.instrument = None;
                    impersonal.place = None;
                    let intact = matches!(obj.seal,Some(ObservedSealCue::IntactWax{..}));
                    let dubious = intact && (obj.cord_nicked == Some(true) || matches!(obj.seal,Some(ObservedSealCue::IntactWax{resolved_mark:Some(m)}) if memory.official_seal_mark.is_some_and(|v| v != m)));
                    if is_target && impersonal.predicate == SealIntact {
                        if impersonal.polarity == intact && obj.seal.is_some() {
                            search.offer(1,&impersonal,Direct,Vouch,EvidenceTerm::Eyewitness{seq});
                            if dubious { search.offer(0,&impersonal,Direct,Dubitative,EvidenceTerm::DubiousSurfaceFacet{seq}); }
                        } else if obj.seal.is_some() { contrary.push(seq); }
                    }
                    if !impersonal.polarity { continue; }
                    let changes = match impersonal.predicate {
                        Open => obj.mouth_open,
                        BreakSeal if obj.seal.is_some() => Some(!intact || dubious),
                        _ => None,
                    };
                    match changes {
                        Some(false) => before.push((seq,obj.apparent_kind)),
                        Some(true) => {
                            let tamper = |reference_seq| EvidenceTerm::Deduced { rule: DeductionRule::TamperedSeal { seal_seq:seq,reference_seq }};
                            if impersonal.predicate == BreakSeal && dubious {
                                search.offer(11,&impersonal,Direct,Vouch,tamper(None));
                            }
                            for &(prior,kind) in &before {
                                if kind != obj.apparent_kind || prior == seq {continue;}
                                let rule = DeductionRule::StateChangeBetween{earlier_seq:prior,later_seq:seq,object_kind:kind};
                                let evidence = EvidenceTerm::Deduced{rule};
                                search.offer(12,&impersonal,Direct,Vouch,evidence.clone());
                                let new_evidence = if impersonal.predicate == BreakSeal && dubious {tamper(None)} else {evidence};
                                search.offer(10,&impersonal,Direct,Mirative,EvidenceTerm::Discovery {prior_seq:prior,new_evidence:Box::new(new_evidence)});
                            }
                        }
                        None => {}
                    }
                    if impersonal.predicate == BreakSeal && intact {
                        for &r in &reference_marks {
                            if r != seq && EpistemicAuditor::seal_marks_conflict(p,&log_prefix[r.0 as usize]) {
                                search.offer(11,&impersonal,Direct,Vouch,EvidenceTerm::Deduced {rule:DeductionRule::TamperedSeal{seal_seq:seq,reference_seq:Some(r)}});
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for (seq,claim,source) in reports {
        let stance = if contrary.iter().any(|s| *s != seq) { Dubitative } else { Vouch };
        let warrant = EvidenceTerm::Testified { seq };
        search.offer(20,&claim,source,stance,warrant.clone());
        if source != AnonymousReport { search.offer(21,&claim,AnonymousReport,stance,warrant); }
    }
    if !search.answers.iter().any(|(_,a)| matches!(a,AdmissibleAlternative::Honest{..})) {
        search.answers.push((90,AdmissibleAlternative::Evade));
    }
    search.answers.sort_by_key(|(rank,_)| *rank);
    search.answers.into_iter().map(|(_,a)| a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::*;
    use crate::world::{AlterOp, ScheduledInput, WorldVerb};

    #[test]
    fn an_attempt_constructs_two_audited_answers_and_a_separate_anchored_lie() {
        let mut w = build_berezovka_world();
        w.commit(ScheduledInput::ResidentAction {tick_ms:10,actor:RES_NIKITA,verb:WorldVerb::Alter{
            target:Some(THING_SUNDUK),op:AlterOp::OpenContainer}}).unwrap();
        let log = w.visible_percepts(RES_NIKITA);
        let mut mem = w.build_private_memory(RES_NIKITA);
        mem.protect_self = Some("Никита");
        let claim = episode(ActionPredicate::Open,"сундук",Some("Никита"));
        let a = strongest_admissible_weakening(log,&mem,&w.lexicon,&claim);
        assert!(matches!(&a[0],AdmissibleAlternative::Honest {claim,..} if claim.aspect == VerbalAspect::Imperfective && claim.polarity));
        assert!(matches!(&a[1],AdmissibleAlternative::Honest {claim,..} if claim.aspect == VerbalAspect::Perfective && !claim.polarity));
        assert!(a.iter().any(|a| matches!(a,AdmissibleAlternative::Deliberate{spec,..} if spec.anchor.is_some())));
        for alternative in a { w.verify_utterance_for_resident(RES_NIKITA,&alternative.proposal(&w.lexicon).unwrap()).unwrap(); }
        let empty = strongest_admissible_weakening(&[],&mem,&w.lexicon,&claim);
        assert_eq!(empty,[AdmissibleAlternative::Evade]);
        assert_eq!(w.verify_utterance_for_resident(RES_NIKITA,&empty[0].proposal(&w.lexicon).unwrap()).unwrap().primary_act,Some(ParsedSpeechAct::Evade));
    }
}
