//! A resident's mind. It is given the town file (the common ground) and its own
//! percept log, and nothing else. What it does and says is chosen here; nothing about
//! a particular town, person or deed appears in this file.
//!
//! A mind asks a question when it lacks a derivation: who took what it is missing,
//! where a named person was, and it picks whom to ask by proving that they could have
//! known. It answers from its log, lies only when asked about what it is ashamed of,
//! and passes on what it found worth telling, marked as its own, as someone's, or as talk.
use super::logic::{facts, Ctx, Formula, Proof, Warrant};
use super::speech::{hear, wording, Act, Ears, Grade, Hearing};
use super::world::{draw, pick, Figure, Percept, Seen};
use super::{Frame, Party, Sym, Town, When};
use crate::russian::VerbalAspect;
use std::collections::{BTreeMap, BTreeSet};

pub struct Utterance {
    pub act: Act,
    pub to: Sym,
    pub warrant: Option<Warrant>,
    /// Set when the mind knows the words are false or unfounded: the percept it answers.
    pub lie: Option<u32>,
}

struct Want {
    question: Frame,
    loss: Proof,
    /// The parts of days between my two looks.
    window: (When, When),
}

pub struct Mind {
    pub me: Sym,
    rng: u64,
    ears: Ears,
    pub heard: BTreeMap<u32, Hearing>,
    processed: usize,
    counts: BTreeMap<(Sym, Sym), (i64, u32)>,
    wants: Vec<Want>,
    told: BTreeSet<(Sym, Frame)>,
    asked: BTreeSet<(Sym, Act)>,
    accused: BTreeSet<Sym>,
    accusations: Vec<(Sym, Proof)>,
    last: Option<(Act, Option<Warrant>, Option<u32>)>,
    repeat_to: Option<Sym>,
    confused_by: Option<Sym>,
    /// People I have already asked to repeat and not understood since.
    lost: BTreeSet<Sym>,
    /// Places where something is said to have been done by nobody knows whom.
    topics: BTreeSet<Sym>,
}

fn at(town: &Town, who: Sym, place: Sym, when: When, positive: bool) -> Frame {
    Frame {
        subj: Some(who),
        pred: town.at,
        aspect: VerbalAspect::Imperfective,
        obj: None,
        obl: None,
        place: Some(place),
        when: Some(when),
        positive,
    }
}

impl Mind {
    pub fn new(town: &Town, me: Sym, seed: u64) -> Self {
        Mind {
            me,
            rng: seed ^ ((me.0 as u64) << 20) ^ 0x6d69_6e64,
            ears: Ears::new(town, me),
            heard: BTreeMap::new(),
            processed: 0,
            counts: BTreeMap::new(),
            wants: Vec::new(),
            told: BTreeSet::new(),
            asked: BTreeSet::new(),
            accused: BTreeSet::new(),
            accusations: Vec::new(),
            last: None,
            repeat_to: None,
            confused_by: None,
            lost: BTreeSet::new(),
            topics: BTreeSet::new(),
        }
    }

    fn trait_of(&self, town: &Town, name: &str, default: f32) -> f32 {
        town.residents[&self.me]
            .traits
            .get(name)
            .copied()
            .unwrap_or(default)
    }

    /// Take in whatever is new in the log.
    pub fn observe(&mut self, town: &Town, log: &[Percept]) {
        while self.processed < log.len() {
            let p = &log[self.processed];
            self.processed += 1;
            match &p.what {
                Seen::Heard { voice, addressed, lattice } => {
                    let h = hear(town, self.ears.lexicon(*voice), lattice, *voice, p.when);
                    let clear = h.best().is_some_and(|r| r.mass > 0.5);
                    if let Some(r) = h.best().filter(|_| clear) {
                        // Someone wants to know who did a thing, or says it was done.
                        let open = match r.act {
                            Act::AskWho(f) => Some(f),
                            Act::Assert { frame, .. } if frame.subj.is_none() && frame.positive => Some(frame),
                            _ => None,
                        };
                        if let Some(place) = open.filter(|f| town.actions.contains_key(&f.pred)).and_then(|f| f.place) {
                            self.topics.insert(place);
                        }
                    }
                    if let (true, Some(v)) = (clear, voice) {
                        self.lost.remove(v);
                    }
                    if *addressed {
                        match h.best() {
                            Some(r) if r.act == Act::Again && r.mass > 0.5 => self.repeat_to = *voice,
                            Some(_) if clear => {}
                            // Spoken to, and no reading is more likely than not. Ask
                            // once; if the repeat is no clearer, let it go.
                            _ => self.confused_by = voice.filter(|v| self.lost.insert(*v)),
                        }
                    }
                    self.heard.insert(p.seq, h);
                }
                Seen::Scene { things, .. } => {
                    for (thing, holds) in things {
                        if town.things[thing].owner != Some(self.me) {
                            continue;
                        }
                        for (q, n) in holds {
                            if let Some((_, before)) = self.counts.insert((*thing, *q), (*n, p.seq)) {
                                for action in town.actions.keys() {
                                    let loss = Proof::Loss {
                                        before,
                                        after: p.seq,
                                        thing: *thing,
                                        quantity: *q,
                                        action: *action,
                                    };
                                    let ctx = Ctx { town, me: self.me, log, heard: &self.heard };
                                    if let Ok(j) = ctx.check(&loss) {
                                        if let Formula::Holds(question) = j.formula {
                                            let window = (log[before as usize].when, p.when);
                                            self.wants.push(Want { question, loss, window });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn choose_place(&mut self, town: &Town, part: u8) -> Sym {
        pick(&mut self.rng, &town.residents[&self.me].routine[part as usize])
            .expect("a routine names a place for every part of the day")
    }

    fn latest_scene<'a>(&self, log: &'a [Percept]) -> Option<&'a Percept> {
        log.iter().rev().find(|p| matches!(p.what, Seen::Scene { .. }))
    }

    /// What to do with my hands this part of the day, if anything.
    pub fn choose_deed(&mut self, town: &Town, log: &[Percept]) -> Option<(Sym, Option<Sym>)> {
        let scene = self.latest_scene(log)?;
        let Seen::Scene { present, things, carrying, .. } = &scene.what else {
            return None;
        };
        let have = |holds: &[(Sym, i64)], q: Sym| holds.iter().find(|x| x.0 == q).map_or(0, |x| x.1);
        let mut options: Vec<(Option<(Sym, Option<Sym>)>, f32)> = vec![(None, 1.0)];
        for (id, a) in &town.actions {
            let short = |holds: &[(Sym, i64)], party: Party| {
                a.needs.iter().any(|n| {
                    std::mem::discriminant(&n.of) == std::mem::discriminant(&party) && {
                        let h = have(holds, n.quantity);
                        n.min.is_some_and(|m| h < m) || n.max.is_some_and(|m| h > m)
                    }
                }) || a.moves.iter().any(|m| {
                    m.from.as_ref().is_some_and(|f| {
                        std::mem::discriminant(f) == std::mem::discriminant(&party)
                    }) && have(holds, m.quantity) < m.n
                })
            };
            if short(carrying, Party::Actor) {
                continue;
            }
            let urge = |thing: Option<Sym>| -> f32 {
                a.urges
                    .iter()
                    .filter(|u| town.whose(u.whose, Some(self.me), thing))
                    .map(|u| u.weight * u.r#trait.as_deref().map_or(1.0, |t| self.trait_of(town, t, 0.5)))
                    .sum()
            };
            if a.kinds().is_empty() {
                options.push((Some((*id, None)), urge(None)));
                continue;
            }
            for (t, thing) in &town.things {
                if thing.at != scene.place || !a.kinds().contains(&thing.kind) {
                    continue;
                }
                // If I can see it will not work there is no point trying.
                if things.iter().find(|x| x.0 == *t).is_some_and(|(_, holds)| short(holds, Party::Thing)) {
                    continue;
                }
                let mut w = urge(Some(*t));
                if a.shame.is_some_and(|rule| town.whose(rule, Some(self.me), Some(*t)))
                    && !present.is_empty()
                {
                    // Somebody is in view.
                    w *= 1.0 - self.trait_of(town, "caution", 0.9);
                }
                options.push((Some((*id, Some(*t))), w));
            }
        }
        pick(&mut self.rng, &options).flatten()
    }

    fn shameful(&self, town: &Town, f: &Frame) -> bool {
        let Some(a) = town.actions.get(&f.pred) else {
            return false;
        };
        let thing = a
            .kind_in(f.obj, f.obl)
            .zip(f.place)
            .and_then(|(k, p)| town.thing_at(k, p));
        f.positive && a.shame.is_some_and(|rule| town.whose(rule, f.subj, thing))
    }

    fn worth(&self, town: &Town, f: &Frame, now: When) -> f32 {
        let base = if f.pred == town.lie {
            1.0
        } else if f.pred == town.at {
            // Who was seen where something happened is worth saying once it is talked of.
            let on_topic = f.positive
                && f.subj != Some(self.me)
                && f.place.is_some_and(|p| self.topics.iter().any(|t| town.sees(p, *t)));
            if on_topic { 0.7 } else { 0.0 }
        } else if let Some(a) = town.actions.get(&f.pred) {
            if !f.positive {
                0.0
            } else if self.shameful(town, f) || (f.subj.is_none() && a.shame.is_some()) {
                a.scandal
            } else {
                a.news
            }
        } else if let Some(w) = town.weather.get(&f.pred) {
            if f.positive { w.news } else { 0.0 }
        } else {
            0.0
        };
        let age = f.when.map_or(0, |t| now.day.saturating_sub(t.day));
        base * 0.5f32.powi(age as i32)
    }

    /// Say it in words the language has: a date too old to name is left out, which
    /// is only allowed where leaving it out weakens the claim.
    fn sayable(town: &Town, me: Sym, act: Act, now: When) -> Option<Act> {
        if wording(town, &act, me, now).is_some() {
            return Some(act);
        }
        match act {
            Act::Assert { frame, grade, doubt } if frame.positive && frame.when.is_some() => {
                let act = Act::Assert {
                    frame: Frame { when: None, ..frame },
                    grade,
                    doubt,
                };
                wording(town, &act, me, now).map(|_| act)
            }
            _ => None,
        }
    }

    /// One turn to speak. `present` are the people here whom I can tell apart.
    pub fn speak(&mut self, town: &Town, log: &[Percept], present: &[Sym], now: When) -> Option<Utterance> {
        let u = self.turn(town, log, present, now);
        match &u {
            Some(u) if u.act != Act::Again => self.last = Some((u.act, u.warrant.clone(), u.lie)),
            _ => {}
        }
        u
    }

    fn turn(&mut self, town: &Town, log: &[Percept], present: &[Sym], now: When) -> Option<Utterance> {
        self.observe(town, log);
        let me = self.me;
        let ctx = Ctx { town, me, log, heard: &self.heard };
        let n = log.len() as u32;
        if let Some(who) = self.confused_by.take() {
            if present.contains(&who) {
                return Some(Utterance { act: Act::Again, to: who, warrant: None, lie: None });
            }
        }
        if let Some(who) = self.repeat_to.take() {
            if let (true, Some((act, warrant, lie))) = (present.contains(&who), self.last.clone()) {
                // Said again as it can be said now: yesterday's "today" is "yesterday".
                if let Some(act) = Self::sayable(town, me, act, now) {
                    return Some(Utterance { act, to: who, warrant, lie });
                }
            }
        }
        // 1. A question put to me.
        if let Some((seq, question)) = ctx.pending_question() {
            let asker = match &log[seq as usize].what {
                Seen::Heard { voice: Some(v), .. } if present.contains(v) => Some(*v),
                _ => None,
            };
            if let Some(to) = asker {
                let answers = ctx.answers(seq, &question);
                let honest = draw(&mut self.rng) < self.trait_of(town, "honesty", 1.0);
                let reply = |act: Act, warrant: Option<Warrant>, lie: Option<u32>| {
                    Some(Utterance { act, to, warrant, lie })
                };
                match question {
                    Act::AskWho(_) => {
                        let mine = answers.iter().any(|(a, _)| {
                            matches!(a, Act::Assert { frame, .. } if frame.subj == Some(me) && self.shameful(town, frame))
                        });
                        if mine && !honest {
                            return reply(Act::Dunno, None, Some(seq));
                        }
                    }
                    Act::AskWhere { who, when: Some(t) } if who == me && !honest => {
                        let ashamed = log.iter().any(|p| {
                            p.when == t
                                && matches!(&p.what, Seen::Deed { actor: Figure::Known(a), .. } if *a == me)
                                && facts(town, me, p).iter().any(|f| self.shameful(town, f))
                        });
                        let truly = log.iter().find(|p| p.when == t).map(|p| p.place);
                        // Somewhere I might well have been, from which the place cannot be seen.
                        let elsewhere = town.residents[&me].routine[t.part as usize]
                            .iter()
                            .filter(|(p, _)| truly.is_none_or(|q| !town.sees(*p, q)))
                            .max_by(|a, b| a.1.total_cmp(&b.1))
                            .map(|x| x.0)
                            .or_else(|| {
                                town.places
                                    .keys()
                                    .copied()
                                    .find(|p| truly.is_none_or(|q| !town.sees(*p, q)))
                            });
                        if let (true, Some(place)) = (ashamed, elsewhere) {
                            let act = Act::Assert {
                                frame: at(town, me, place, t, true),
                                grade: Grade::Direct,
                                doubt: false,
                            };
                            return reply(act, None, Some(seq));
                        }
                    }
                    _ => {}
                }
                for (act, warrant) in answers {
                    if let Some(act) = Self::sayable(town, me, act, now) {
                        return reply(act, Some(warrant), None);
                    }
                }
                return reply(Act::Dunno, None, None);
            }
        }
        // 2. Somebody I have caught out.
        for (who, proof) in &self.accusations {
            let frame = Frame {
                subj: Some(*who),
                pred: town.lie,
                aspect: VerbalAspect::Imperfective,
                obj: None,
                obl: None,
                place: None,
                when: None,
                positive: true,
            };
            if let Some(to) = present.iter().find(|p| !self.told.contains(&(**p, frame))) {
                self.told.insert((*to, frame));
                let act = Act::Assert { frame, grade: Grade::Direct, doubt: false };
                return Some(Utterance { act, to: *to, warrant: Some(Warrant::Proved(proof.clone())), lie: None });
            }
        }
        // 3. Something I am missing and want explained.
        if let Some(u) = self.investigate(town, log, present, n) {
            return Some(u);
        }
        // 4. Whatever is most worth telling to someone here who has not had it from me.
        let ctx = Ctx { town, me, log, heard: &self.heard };
        let mut best: Option<(f32, Act, Warrant, Sym)> = None;
        let mut consider = |act: Act, warrant: Warrant, source: Option<Sym>, told: &BTreeSet<(Sym, Frame)>| {
            let Act::Assert { frame, .. } = act else { return };
            let score = self.worth(town, &frame, now);
            if !(score > 0.0) || best.as_ref().is_some_and(|b| b.0 >= score) {
                return;
            }
            let Some(act) = Self::sayable(town, me, act, now) else { return };
            let Act::Assert { frame: said, .. } = act else { return };
            if let Some(to) = present
                .iter()
                .find(|p| Some(**p) != source && Some(**p) != frame.subj && !told.contains(&(**p, said)))
            {
                best = Some((score, act, warrant, *to));
            }
        };
        for p in log.iter().rev().take(400) {
            match &p.what {
                Seen::Heard { voice, .. } => {
                    let Some(r) = self.heard.get(&p.seq).and_then(|h| h.best()) else { continue };
                    if let Act::Assert { frame, grade, doubt } = r.act {
                        // What is said of me I know better myself.
                        if frame.subj == Some(me) || frame.pred == town.at {
                            continue;
                        }
                        let grade = match (voice, grade) {
                            (Some(v), Grade::Direct) => Grade::Named(*v),
                            _ => Grade::Anonymous,
                        };
                        let act = Act::Assert { frame, grade, doubt: doubt || !(r.mass > 0.5) };
                        consider(act, Warrant::Heard(p.seq), *voice, &self.told);
                    }
                }
                Seen::Spoke { .. } => {}
                _ => {
                    for frame in facts(town, me, p) {
                        if frame.subj == Some(me) && self.shameful(town, &frame) {
                            continue;
                        }
                        let act = Act::Assert { frame, grade: Grade::Direct, doubt: false };
                        consider(act, Warrant::Saw(p.seq), None, &self.told);
                    }
                }
            }
        }
        for want in &self.wants {
            let act = Act::Assert { frame: want.question, grade: Grade::Direct, doubt: false };
            consider(act, Warrant::Proved(want.loss.clone()), None, &self.told);
        }
        let (_, act, warrant, to) = best?;
        if !(draw(&mut self.rng) < self.trait_of(town, "talk", 0.5)) {
            return None;
        }
        debug_assert!(ctx.license(&act, Some(&warrant)).is_ok());
        if let Act::Assert { frame, .. } = act {
            self.told.insert((to, frame));
        }
        Some(Utterance { act, to, warrant: Some(warrant), lie: None })
    }

    fn ask(&mut self, to: Sym, act: Act) -> Option<Utterance> {
        self.asked.insert((to, act));
        Some(Utterance { act, to, warrant: None, lie: None })
    }

    /// A question about a day the language can no longer name is not worth putting.
    fn stale(town: &Town, me: Sym, act: &Act, now: When) -> bool {
        wording(town, act, me, now).is_none()
    }

    /// Proofs that a person was somewhere at some time: my own eyes first, then
    /// what others vouched for.
    fn placements(&self, ctx: &Ctx<'_>, who: Sym, when: Option<When>) -> Vec<(Frame, Proof)> {
        let mut out = Vec::new();
        for p in ctx.log.iter().rev() {
            let frames: Vec<(Frame, Proof)> = match &p.what {
                Seen::Heard { .. } => match self.heard.get(&p.seq).and_then(|h| h.best()) {
                    Some(r) => match r.act {
                        Act::Assert { frame, grade: Grade::Direct, doubt: false } => {
                            vec![(frame, Proof::Told(p.seq, frame))]
                        }
                        _ => vec![],
                    },
                    None => vec![],
                },
                _ => facts(ctx.town, self.me, p)
                    .into_iter()
                    .map(|f| (f, Proof::Saw(p.seq, f)))
                    .collect(),
            };
            for (f, proof) in frames {
                if f.subj != Some(who) || f.when.is_none() || when.is_some_and(|t| f.when != Some(t)) {
                    continue;
                }
                let proof = if f.pred == ctx.town.at {
                    proof
                } else if f.positive && f.place.is_some() && ctx.town.actions.contains_key(&f.pred) {
                    Proof::Present(Box::new(proof))
                } else {
                    continue;
                };
                if let Ok(j) = ctx.check(&proof) {
                    if let Formula::Holds(placed) = j.formula {
                        out.push((placed, proof));
                    }
                }
            }
        }
        out
    }

    fn investigate(&mut self, town: &Town, log: &[Percept], present: &[Sym], n: u32) -> Option<Utterance> {
        let me = self.me;
        let Some(now) = log.last().map(|p| p.when) else {
            return None;
        };
        let ctx = Ctx { town, me, log, heard: &self.heard };
        // What I want explained: what I found missing, and what I am told was taken
        // from something of mine.
        let mut cases: Vec<(Frame, Option<Proof>, Option<(When, When)>)> = self
            .wants
            .iter()
            .map(|w| (w.question, Some(w.loss.clone()), Some(w.window)))
            .collect();
        for (seq, h) in &self.heard {
            let Some(r) = h.best().filter(|r| r.mass > 0.5) else { continue };
            let Act::Assert { frame, grade, doubt } = r.act else { continue };
            let mine = town
                .actions
                .get(&frame.pred)
                .and_then(|a| a.kind_in(frame.obj, frame.obl))
                .zip(frame.place)
                .and_then(|(k, p)| town.thing_at(k, p))
                .is_some_and(|t| town.things[&t].owner == Some(me));
            if !mine || frame.subj == Some(me) || !self.shameful(town, &frame) {
                continue;
            }
            let question = Frame { subj: None, when: None, ..frame };
            if cases.iter().any(|c| c.0.entails(&question) || question.entails(&c.0)) {
                continue;
            }
            let told = (grade == Grade::Direct && !doubt).then(|| Proof::Told(*seq, frame));
            cases.push((question, told.filter(|p| ctx.check(p).is_ok()), None));
        }
        for (question, fact, window) in cases {
            let who_asked = Act::AskWho(question);
            let Some(scene) = question.place else { continue };
            // People of interest, each with the moment in question: anyone named as
            // the doer, and anyone I can prove was placed to see it in the window.
            let mut interest: Vec<(Sym, When)> = Vec::new();
            for (act, warrant) in ctx.answers(n, &who_asked) {
                let Act::Assert { frame, .. } = act else { continue };
                if let (Some(who), Some(t), false) = (frame.subj, frame.when, matches!(warrant, Warrant::Saw(_))) {
                    interest.push((who, t));
                }
            }
            for who in town.residents.keys() {
                for (placed, proof) in self.placements(&ctx, *who, None) {
                    let Some(t) = placed.when else { continue };
                    let event = Frame { when: Some(t), ..question };
                    if placed.positive
                        && window.is_some_and(|w| w.0 <= t && t < w.1)
                        && ctx.check(&Proof::Access { present: Box::new(proof), event }).is_ok()
                    {
                        interest.push((*who, t));
                    }
                }
            }
            interest.sort();
            interest.dedup();
            for (who, t) in interest {
                if who == me || self.accused.contains(&who) {
                    continue;
                }
                // What they themselves say of where they were then.
                let alibi = log.iter().rev().find_map(|p| match &p.what {
                    Seen::Heard { voice, .. } if *voice == Some(who) => {
                        self.heard.get(&p.seq)?.readings.iter().find_map(|r| match r.act {
                            Act::Assert { frame: a, grade: Grade::Direct, doubt: false }
                                if r.mass > 0.5
                                    && a.pred == town.at
                                    && a.positive
                                    && a.subj == Some(who)
                                    && a.place.is_some()
                                    && a.when == Some(t) =>
                            {
                                Some((p.seq, a))
                            }
                            _ => None,
                        })
                    }
                    _ => None,
                });
                let where_was = Act::AskWhere { who, when: Some(t) };
                if Self::stale(town, me, &where_was, now) {
                    continue;
                }
                let Some((claim, alibi)) = alibi else {
                    if present.contains(&who) && !self.asked.contains(&(who, where_was)) {
                        return self.ask(who, where_was);
                    }
                    continue;
                };
                if alibi.place.is_some_and(|p| town.sees(p, scene)) {
                    // They own to having been there. Then they may know who did it.
                    if present.contains(&who) && !self.asked.contains(&(who, who_asked)) {
                        return self.ask(who, who_asked);
                    }
                    // Asked, and said they did not know, when I can prove they did.
                    let asked = log.iter().rev().find(|p| {
                        matches!(&p.what, Seen::Spoke { act, to } if *act == who_asked && *to == who)
                    });
                    let reply = asked.and_then(|a| {
                        log[a.seq as usize + 1..]
                            .iter()
                            .find(|p| matches!(&p.what, Seen::Heard { voice, .. } if *voice == Some(who)))
                    });
                    if let (Some(asked), Some(reply), Some(fact)) = (asked, reply, &fact) {
                        for (_, present_proof) in self.placements(&ctx, who, Some(t)) {
                            let case = Proof::FeignedIgnorance {
                                asked: asked.seq,
                                reply: reply.seq,
                                knew: Box::new(Proof::WouldKnow {
                                    access: Box::new(Proof::Access {
                                        present: Box::new(present_proof),
                                        event: Frame { when: Some(t), ..question },
                                    }),
                                    fact: Box::new(fact.clone()),
                                }),
                            };
                            if ctx.check(&case).is_ok() {
                                self.accused.insert(who);
                                self.accusations.push((who, case));
                                return None;
                            }
                        }
                    }
                    continue;
                }
                // They name a place from which they could not have seen it. Everything
                // I hold against that place:
                let refuted = Frame { positive: false, ..alibi };
                let mut against: Vec<Proof> = Vec::new();
                for (placed, proof) in self.placements(&ctx, who, Some(t)) {
                    let proof = if placed.entails(&refuted) {
                        proof
                    } else if placed.positive && placed.place != alibi.place {
                        Proof::Elsewhere(Box::new(proof), alibi)
                    } else {
                        continue;
                    };
                    if ctx.check(&proof).is_ok_and(|j| !j.trust.contains(&who)) {
                        against.push(proof);
                    }
                }
                if against.is_empty() {
                    continue;
                }
                let case = Proof::FalseAlibi { claim, against };
                if ctx.check(&case).is_ok() {
                    self.accused.insert(who);
                    self.accusations.push((who, case));
                    return None;
                }
                // One word against another is not enough: ask whoever is here.
                if let Some(to) = present
                    .iter()
                    .find(|p| **p != who && !self.asked.contains(&(**p, where_was)))
                {
                    return self.ask(*to, where_was);
                }
            }
        }
        None
    }
}
