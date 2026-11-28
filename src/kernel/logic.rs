//! What one resident may conclude and say from its own percept log, and the checker
//! that decides it. Proof terms are untrusted; only leaves read the log. The laws used
//! are the town's public ones: a body is in one place, an actor is where the deed is,
//! quantities move only by deeds, and who can see what from where in what light.
//!
//! Knowledge of other minds is derived the same way. "She could have known" is a
//! theorem about where she stood and how light it was, not a guess.
use super::speech::{Act, Grade, Hearing};
use super::world::{Figure, Percept, Seen};
use super::{Frame, Party, Sym, Town, When};
use crate::russian::VerbalAspect;
use std::collections::{BTreeMap, BTreeSet};

pub struct Ctx<'a> {
    pub town: &'a Town,
    pub me: Sym,
    pub log: &'a [Percept],
    /// The decoding of each speech percept in the log, by sequence number.
    pub heard: &'a BTreeMap<u32, Hearing>,
}

/// Everything one percept shows to be the case.
pub fn facts(town: &Town, me: Sym, p: &Percept) -> Vec<Frame> {
    let at = |who: Sym, place: Sym, positive: bool| Frame {
        subj: Some(who),
        pred: town.at,
        aspect: VerbalAspect::Imperfective,
        obj: None,
        obl: None,
        place: Some(place),
        when: Some(p.when),
        positive,
    };
    let mut out = Vec::new();
    match &p.what {
        Seen::Scene { present, surveyed, .. } => {
            out.push(at(me, p.place, true));
            for (figure, place) in present {
                if let Figure::Known(who) = figure {
                    out.push(at(*who, *place, true));
                }
            }
            // In a place lit well enough to know every face, not seeing someone
            // there is seeing that they are not there.
            for place in surveyed {
                for who in town.residents.keys() {
                    let here = if *who == me {
                        *place == p.place
                    } else {
                        present.contains(&(Figure::Known(*who), *place))
                    };
                    if !here {
                        out.push(at(*who, *place, false));
                    }
                }
            }
        }
        Seen::Deed { at: place, actor, action, thing, done } => {
            let Some(a) = town.actions.get(action) else {
                return out;
            };
            let deed = Frame {
                subj: match actor {
                    Figure::Known(who) => Some(*who),
                    Figure::Someone(_) => None,
                },
                pred: *action,
                aspect: if *done {
                    VerbalAspect::Perfective
                } else {
                    VerbalAspect::Imperfective
                },
                obj: None,
                obl: None,
                place: Some(*place),
                when: Some(p.when),
                positive: true,
            };
            let (obj, obl) = a.slots(thing.and_then(|t| town.things.get(&t)).map(|t| t.kind));
            let deed = Frame { obj, obl, ..deed };
            out.push(deed);
            if !*done {
                // Seen to try and fail: at that moment it was not completed.
                out.push(Frame {
                    aspect: VerbalAspect::Perfective,
                    positive: false,
                    ..deed
                });
            }
        }
        Seen::Weather { id, on } => out.push(Frame {
            subj: None,
            pred: *id,
            aspect: VerbalAspect::Imperfective,
            obj: None,
            obl: None,
            place: None,
            when: Some(p.when),
            positive: *on,
        }),
        Seen::Heard { .. } | Seen::Spoke { .. } => {}
    }
    out
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Formula {
    Holds(Frame),
    /// The person was placed so that, had the event happened, they would have seen it.
    CouldKnow(Sym, Frame),
    /// The event happened and the person was placed and lit so as to see who did it.
    Knew(Sym, Frame),
    /// The person said what they knew to be false, or denied knowing what they knew.
    Lied(Sym),
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Proof {
    /// One of my percepts shows it.
    Saw(u32, Frame),
    /// Someone I could identify told me so, vouching for it themselves.
    Told(u32, Frame),
    /// A thing held more when I looked before than when I looked after, and I did not
    /// take it: somebody did. `action` is the town's deed that moves that quantity out.
    Loss { before: u32, after: u32, thing: Sym, quantity: Sym, action: Sym },
    /// An actor is where the deed is.
    Present(Box<Proof>),
    /// A body is in one place: being at p then refutes being at q then.
    Elsewhere(Box<Proof>, Frame),
    /// From where they stood they could see the place of the event, and there was light.
    Access { present: Box<Proof>, event: Frame },
    /// They could see it, and it happened, in light good enough to know a face.
    WouldKnow { access: Box<Proof>, fact: Box<Proof> },
    /// They told me where they were; that place is refuted by my own eyes, or by two
    /// people independently.
    FalseAlibi { claim: u32, against: Vec<Proof> },
    /// I asked who did it, they said they did not know, and they knew.
    FeignedIgnorance { asked: u32, reply: u32, knew: Box<Proof> },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProofError {
    NoSuchPercept,
    NotShown,
    NotSaid,
    WrongPremise,
    NoLoss,
    NotInView,
    TooDark,
    NotIndependent,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Judgement {
    pub formula: Formula,
    /// Whose word the conclusion rests on.
    pub trust: BTreeSet<Sym>,
    /// Whether any of my own percepts of the fact itself is among the grounds.
    pub own_eyes: bool,
}

type Checked = Result<Judgement, ProofError>;

fn holds(frame: Frame) -> Judgement {
    Judgement {
        formula: Formula::Holds(frame),
        trust: BTreeSet::new(),
        own_eyes: false,
    }
}

impl Ctx<'_> {
    fn percept(&self, seq: u32) -> Result<&Percept, ProofError> {
        self.log
            .get(seq as usize)
            .filter(|p| p.seq == seq)
            .ok_or(ProofError::NoSuchPercept)
    }

    /// The voice and decoding of a speech percept.
    pub fn hearing(&self, seq: u32) -> Result<(Option<Sym>, &Hearing), ProofError> {
        match &self.percept(seq)?.what {
            Seen::Heard { voice, .. } => {
                Ok((*voice, self.heard.get(&seq).ok_or(ProofError::NoSuchPercept)?))
            }
            _ => Err(ProofError::NotSaid),
        }
    }

    pub fn check(&self, proof: &Proof) -> Checked {
        let town = self.town;
        match proof {
            Proof::Saw(seq, frame) => {
                let p = self.percept(*seq)?;
                if !facts(town, self.me, p).iter().any(|f| f.entails(frame)) {
                    return Err(ProofError::NotShown);
                }
                Ok(Judgement {
                    own_eyes: true,
                    ..holds(*frame)
                })
            }
            Proof::Told(seq, frame) => {
                let (voice, hearing) = self.hearing(*seq)?;
                let speaker = voice.filter(|v| *v != self.me).ok_or(ProofError::NotSaid)?;
                // More likely than not that this is what was vouched for.
                if !(hearing.entailed(frame, Grade::Direct.rank(), false) > 0.5) {
                    return Err(ProofError::NotSaid);
                }
                let mut j = holds(*frame);
                j.trust.insert(speaker);
                Ok(j)
            }
            Proof::Loss { before, after, thing, quantity, action } => {
                let count = |seq: u32| -> Result<i64, ProofError> {
                    match &self.percept(seq)?.what {
                        Seen::Scene { things, .. } => things
                            .iter()
                            .find(|(t, _)| t == thing)
                            .and_then(|(_, holds)| holds.iter().find(|(q, _)| q == quantity))
                            .map(|(_, n)| *n)
                            .ok_or(ProofError::NotShown),
                        _ => Err(ProofError::NotShown),
                    }
                };
                let th = town.things.get(thing).ok_or(ProofError::WrongPremise)?;
                let a = town.actions.get(action).ok_or(ProofError::WrongPremise)?;
                // Only a quantity that the town's deeds never create or destroy can be
                // missed: for such a quantity, less of it here means someone moved it.
                let conserved = town.actions.values().all(|a| {
                    a.moves
                        .iter()
                        .all(|m| m.quantity != *quantity || (m.from.is_some() && m.to.is_some()))
                });
                let moves_out = conserved
                    && a.kinds().contains(&th.kind)
                    && a.moves
                        .iter()
                        .any(|m| m.quantity == *quantity && matches!(m.from, Some(Party::Thing)));
                if before >= after || !moves_out {
                    return Err(ProofError::WrongPremise);
                }
                // What I took out myself in between accounts for that much of it.
                let mine: i64 = self.log[*before as usize..*after as usize]
                    .iter()
                    .filter_map(|p| match &p.what {
                        Seen::Deed { actor: Figure::Known(who), action: did, thing: t, done: true, .. }
                            if *who == self.me && t.as_ref() == Some(thing) =>
                        {
                            town.actions.get(did).map(|a| {
                                a.moves
                                    .iter()
                                    .filter(|m| m.quantity == *quantity)
                                    .map(|m| match (&m.from, &m.to) {
                                        (Some(Party::Thing), _) => m.n,
                                        (_, Some(Party::Thing)) => -m.n,
                                        _ => 0,
                                    })
                                    .sum::<i64>()
                            })
                        }
                        _ => None,
                    })
                    .sum();
                if !(count(*before)? - mine > count(*after)?) {
                    return Err(ProofError::NoLoss);
                }
                // Deeds follow the look within a part of the day. If the two looks were
                // in consecutive parts, the taking was in the first of them.
                let (t0, t1) = (self.percept(*before)?.when, self.percept(*after)?.when);
                let parts = town.parts.len() as u32;
                let consecutive = t1.day * parts + t1.part as u32 == t0.day * parts + t0.part as u32 + 1;
                Ok(Judgement {
                    own_eyes: true,
                    ..holds(Frame {
                        subj: None,
                        pred: *action,
                        aspect: VerbalAspect::Perfective,
                        obj: a.slots(Some(th.kind)).0,
                        obl: a.slots(Some(th.kind)).1,
                        place: Some(th.at),
                        when: consecutive.then_some(t0),
                        positive: true,
                    })
                })
            }
            Proof::Present(deed) => {
                let mut j = self.check(deed)?;
                let Formula::Holds(f) = j.formula else {
                    return Err(ProofError::WrongPremise);
                };
                if !f.positive || !town.actions.contains_key(&f.pred) || f.subj.is_none() || f.place.is_none() {
                    return Err(ProofError::WrongPremise);
                }
                j.formula = Formula::Holds(Frame {
                    subj: f.subj,
                    pred: town.at,
                    aspect: VerbalAspect::Imperfective,
                    obj: None,
                    obl: None,
                    place: f.place,
                    when: f.when,
                    positive: true,
                });
                Ok(j)
            }
            Proof::Elsewhere(at, claim) => {
                let mut j = self.check(at)?;
                let Formula::Holds(f) = j.formula else {
                    return Err(ProofError::WrongPremise);
                };
                let same_moment = f.pred == town.at
                    && f.positive
                    && f.subj.is_some()
                    && f.subj == claim.subj
                    && f.when.is_some()
                    && f.when == claim.when;
                let other_place = matches!((f.place, claim.place), (Some(p), Some(q)) if p != q);
                if !same_moment || !other_place || !claim.positive {
                    return Err(ProofError::WrongPremise);
                }
                j.formula = Formula::Holds(Frame {
                    positive: false,
                    ..*claim
                });
                Ok(j)
            }
            Proof::Access { present, event } => {
                let mut j = self.check(present)?;
                let Formula::Holds(f) = j.formula else {
                    return Err(ProofError::WrongPremise);
                };
                let (Some(who), Some(from), Some(t)) = (f.subj, f.place, f.when) else {
                    return Err(ProofError::WrongPremise);
                };
                let (Some(to), Some(then)) = (event.place, event.when) else {
                    return Err(ProofError::WrongPremise);
                };
                if f.pred != town.at || !f.positive || t != then {
                    return Err(ProofError::WrongPremise);
                }
                if !town.sees(from, to) {
                    return Err(ProofError::NotInView);
                }
                if !(town.light(to, t.part) * town.clarity(from, to) >= town.see_light) {
                    return Err(ProofError::TooDark);
                }
                j.formula = Formula::CouldKnow(who, *event);
                Ok(j)
            }
            Proof::WouldKnow { access, fact } => {
                let mut j = self.check(access)?;
                let happened = self.check(fact)?;
                let (Formula::CouldKnow(who, event), Formula::Holds(f)) = (&j.formula, &happened.formula)
                else {
                    return Err(ProofError::WrongPremise);
                };
                if !f.entails(event) || !event.positive {
                    return Err(ProofError::WrongPremise);
                }
                let (Proof::Access { present, .. }, Some(to), Some(t)) =
                    (access.as_ref(), event.place, event.when)
                else {
                    return Err(ProofError::WrongPremise);
                };
                let Formula::Holds(stood) = self.check(present)?.formula else {
                    return Err(ProofError::WrongPremise);
                };
                let from = stood.place.ok_or(ProofError::WrongPremise)?;
                if !(town.light(to, t.part) * town.clarity(from, to) >= town.recognize_light) {
                    return Err(ProofError::TooDark);
                }
                let (who, event) = (*who, *event);
                j.trust.extend(happened.trust.iter().copied());
                j.own_eyes |= happened.own_eyes;
                j.formula = Formula::Knew(who, event);
                Ok(j)
            }
            Proof::FalseAlibi { claim, against } => {
                let (voice, hearing) = self.hearing(*claim)?;
                let who = voice.filter(|v| *v != self.me).ok_or(ProofError::NotSaid)?;
                let alibi = hearing
                    .readings
                    .iter()
                    .find_map(|r| match r.act {
                        Act::Assert { frame, grade: Grade::Direct, doubt: false }
                            if r.mass > 0.5
                                && frame.pred == town.at
                                && frame.positive
                                && frame.subj == Some(who)
                                && frame.place.is_some()
                                && frame.when.is_some() =>
                        {
                            Some(frame)
                        }
                        _ => None,
                    })
                    .ok_or(ProofError::NotSaid)?;
                let refuted = Frame {
                    positive: false,
                    ..alibi
                };
                let mut trust = BTreeSet::new();
                let mut own_eyes = false;
                for proof in against {
                    let j = self.check(proof)?;
                    match j.formula {
                        Formula::Holds(f) if f.entails(&refuted) => {}
                        _ => return Err(ProofError::WrongPremise),
                    }
                    // The accused's own word is no evidence against the alibi's refutation
                    // either way; it is simply not a witness here.
                    if j.trust.contains(&who) {
                        return Err(ProofError::NotIndependent);
                    }
                    own_eyes |= j.own_eyes && j.trust.is_empty();
                    trust.extend(j.trust);
                }
                if !own_eyes && trust.len() < 2 {
                    return Err(ProofError::NotIndependent);
                }
                Ok(Judgement {
                    formula: Formula::Lied(who),
                    trust,
                    own_eyes,
                })
            }
            Proof::FeignedIgnorance { asked, reply, knew } => {
                let question = match &self.percept(*asked)?.what {
                    Seen::Spoke { act: Act::AskWho(f), to } => (*f, *to),
                    _ => return Err(ProofError::NotSaid),
                };
                let (voice, hearing) = self.hearing(*reply)?;
                let dunno = hearing
                    .readings
                    .iter()
                    .any(|r| r.act == Act::Dunno && r.mass > 0.5);
                // The reply must be the very next thing I heard from the person I asked.
                let next = self.log[*asked as usize + 1..]
                    .iter()
                    .find(|p| matches!(&p.what, Seen::Heard { voice: v, .. } if *v == Some(question.1)))
                    .map(|p| p.seq);
                if voice != Some(question.1) || !dunno || next != Some(*reply) {
                    return Err(ProofError::NotSaid);
                }
                let mut j = self.check(knew)?;
                match j.formula {
                    Formula::Knew(who, event)
                        if who == question.1 && event.subj.is_some() && {
                            let impersonal = Frame { subj: None, ..event };
                            impersonal.entails(&question.0)
                        } => {}
                    _ => return Err(ProofError::WrongPremise),
                }
                j.formula = Formula::Lied(question.1);
                Ok(j)
            }
        }
    }
}

/// On what a resident stands when it speaks.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Warrant {
    Saw(u32),
    Heard(u32),
    Proved(Proof),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    NoWarrant,
    /// The words claim a nearer source than the speaker had.
    GradeEscalated,
    /// The speaker's own source doubted it, or the hearing was not clear, and the
    /// words drop the doubt.
    DoubtDropped,
    NotWhatWasHeard,
    BadProof(ProofError),
    /// «не знаю» from someone whose own log answers the question.
    KnowsBetter,
}

impl Ctx<'_> {
    /// May the resident say this honestly? Questions and requests to repeat are free.
    pub fn license(&self, act: &Act, warrant: Option<&Warrant>) -> Result<(), Refusal> {
        let (frame, grade, doubt) = match act {
            Act::AskWho(_) | Act::AskWhere { .. } | Act::Again => return Ok(()),
            Act::Dunno => {
                return match self.pending_question() {
                    Some((seq, question)) if !self.answers(seq, &question).is_empty() => {
                        Err(Refusal::KnowsBetter)
                    }
                    _ => Ok(()),
                }
            }
            Act::Assert { frame, grade, doubt } => (frame, *grade, *doubt),
        };
        match warrant.ok_or(Refusal::NoWarrant)? {
            Warrant::Saw(seq) => {
                self.check(&Proof::Saw(*seq, *frame))
                    .map_err(Refusal::BadProof)?;
                Ok(())
            }
            Warrant::Proved(proof) => {
                let j = self.check(proof).map_err(Refusal::BadProof)?;
                let ok = match j.formula {
                    Formula::Holds(f) => f.entails(frame),
                    Formula::Lied(who) => {
                        frame.pred == self.town.lie
                            && frame.subj == Some(who)
                            && frame.positive
                            && frame.obj.is_none()
                            && frame.obl.is_none()
                            && frame.place.is_none()
                            && frame.when.is_none()
                    }
                    _ => false,
                };
                if ok { Ok(()) } else { Err(Refusal::NotWhatWasHeard) }
            }
            Warrant::Heard(seq) => {
                let (voice, hearing) = self.hearing(*seq).map_err(Refusal::BadProof)?;
                // What I may call my source: the speaker by name only if I knew the voice
                // and they vouched themselves; otherwise it is only "they say".
                let nearest = match grade {
                    Grade::Direct => return Err(Refusal::GradeEscalated),
                    Grade::Named(x) if voice == Some(x) && x != self.me => Grade::Direct.rank(),
                    Grade::Named(_) => return Err(Refusal::GradeEscalated),
                    Grade::Anonymous => Grade::Anonymous.rank(),
                };
                if hearing.entailed(frame, nearest, false) > 0.5 {
                    return Ok(());
                }
                if hearing.entailed(frame, Grade::Anonymous.rank(), true) > 0.0 {
                    if !doubt {
                        return Err(if hearing.entailed(frame, nearest, true) > 0.0 {
                            Refusal::DoubtDropped
                        } else {
                            Refusal::GradeEscalated
                        });
                    }
                    if hearing.entailed(frame, nearest, true) > 0.0 {
                        return Ok(());
                    }
                    return Err(Refusal::GradeEscalated);
                }
                Err(Refusal::NotWhatWasHeard)
            }
        }
    }

    /// The last question put to me that I have not yet spoken after.
    pub fn pending_question(&self) -> Option<(u32, Act)> {
        for p in self.log.iter().rev() {
            match &p.what {
                Seen::Spoke { .. } => return None,
                Seen::Heard { addressed: true, .. } => {
                    let best = self.heard.get(&p.seq)?.best()?;
                    return match best.act {
                        Act::AskWho(_) | Act::AskWhere { .. } if best.mass > 0.5 => {
                            Some((p.seq, best.act))
                        }
                        _ => None,
                    };
                }
                _ => {}
            }
        }
        None
    }

    /// Everything in my log that answers a question, with what each answer stands on.
    /// The most direct grounds come first.
    pub fn answers(&self, asked: u32, question: &Act) -> Vec<(Act, Warrant)> {
        let fits = |f: &Frame| match question {
            Act::AskWho(q) => f.subj.is_some() && f.positive && Frame { subj: None, ..*f }.entails(q),
            Act::AskWhere { who, when } => {
                f.pred == self.town.at
                    && f.subj == Some(*who)
                    && f.place.is_some()
                    && when.is_none_or(|t| f.when == Some(t))
            }
            _ => false,
        };
        let mut seen = Vec::new();
        let mut looked = Vec::new();
        let mut told = Vec::new();
        for p in self.log[..asked as usize].iter().rev() {
            match &p.what {
                Seen::Heard { voice, .. } => {
                    let Some(best) = self.heard.get(&p.seq).and_then(|h| h.best()) else {
                        continue;
                    };
                    if let Act::Assert { frame, grade, doubt } = best.act {
                        if fits(&frame) {
                            let grade = match (voice, grade) {
                                (Some(v), Grade::Direct) if *v != self.me => Grade::Named(*v),
                                _ => Grade::Anonymous,
                            };
                            let act = Act::Assert {
                                frame,
                                grade,
                                doubt: doubt || !(best.mass > 0.5),
                            };
                            told.push((act, Warrant::Heard(p.seq)));
                        }
                    }
                }
                _ => {
                    for f in facts(self.town, self.me, p) {
                        // A positive place answers "where"; so does having looked and
                        // not found them, if that is all there is.
                        if fits(&f) {
                            let act = Act::Assert {
                                frame: f,
                                grade: Grade::Direct,
                                doubt: false,
                            };
                            if f.positive {
                                seen.push((act, Warrant::Saw(p.seq)));
                            } else {
                                looked.push((act, Warrant::Saw(p.seq)));
                            }
                        }
                    }
                }
            }
        }
        // Newest first within each kind of ground.
        seen.extend(looked);
        seen.extend(told);
        seen
    }

    pub fn when_of(&self, seq: u32) -> Option<When> {
        self.log.get(seq as usize).map(|p| p.when)
    }
}
