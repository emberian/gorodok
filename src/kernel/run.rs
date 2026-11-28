//! Run a town, and read what happened. The reader sees ground truth the residents
//! do not: who meant what, who heard what, and which words were logged as lies.
use super::logic::{Ctx, Formula, Proof, Warrant};
use super::mind::Mind;
use super::speech::{hear, wording, Act, Grade, Lexicon};
use super::world::{draw, Figure, Record, Seen, World};
use super::{Frame, Sym, Town, When};
use crate::russian::DialectProfile;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Arc;

pub struct Sim {
    pub world: World,
    pub minds: BTreeMap<Sym, Mind>,
    /// For each utterance in the record, what it stood on.
    pub warrants: Vec<(usize, Option<Warrant>)>,
    order: u64,
}

impl Sim {
    pub fn new(town: Arc<Town>, seed: u64) -> Self {
        let minds = town
            .residents
            .keys()
            .map(|r| (*r, Mind::new(&town, *r, seed)))
            .collect();
        Sim {
            world: World::new(town, seed),
            minds,
            warrants: Vec::new(),
            order: seed ^ 0x6f72_6465_72,
        }
    }

    fn shuffled(&mut self) -> Vec<Sym> {
        let mut ids: Vec<Sym> = self.minds.keys().copied().collect();
        for i in (1..ids.len()).rev() {
            let j = (draw(&mut self.order) * (i + 1) as f32) as usize;
            ids.swap(i, j.min(i));
        }
        ids
    }

    /// One part of a day: weather, moving, looking, doing, talking.
    pub fn tick(&mut self) {
        let town = self.world.town.clone();
        self.world.turn_weather();
        self.world.grow();
        for r in self.shuffled() {
            let to = self.minds.get_mut(&r).unwrap().choose_place(&town, self.world.now.part);
            self.world.move_to(r, to);
        }
        self.world.look();
        for r in self.shuffled() {
            let mind = self.minds.get_mut(&r).unwrap();
            mind.observe(&town, &self.world.logs[&r]);
            if let Some((action, thing)) = mind.choose_deed(&town, &self.world.logs[&r]) {
                self.world.attempt(r, action, thing);
            }
        }
        for _ in 0..town.talk_rounds {
            for r in self.shuffled() {
                let log = &self.world.logs[&r];
                // Whom I can tell apart here and now: my last look around.
                let present: Vec<Sym> = log
                    .iter()
                    .rev()
                    .find_map(|p| match &p.what {
                        Seen::Scene { present, .. } => Some(
                            present
                                .iter()
                                .filter_map(|(f, place)| match f {
                                    Figure::Known(who) if *place == p.place => Some(*who),
                                    _ => None,
                                })
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                let mind = self.minds.get_mut(&r).unwrap();
                let now = self.world.now;
                let Some(u) = mind.speak(&town, log, &present, now) else {
                    continue;
                };
                let ctx = Ctx { town: &town, me: r, log, heard: &mind.heard };
                let honest = ctx.license(&u.act, u.warrant.as_ref()).is_ok();
                // A lie is let through only if the mind owns up to it in its private
                // record and it answers something actually put to it.
                let lie = u.lie.filter(|seq| {
                    !honest && matches!(log.get(*seq as usize).map(|p| &p.what), Some(Seen::Heard { addressed: true, .. }))
                });
                let words = wording(&town, &u.act, r, now);
                match words {
                    Some(words) if honest || lie.is_some() => {
                        self.warrants.push((self.world.record.len(), u.warrant));
                        self.world.speak(r, u.to, u.act, words, lie);
                    }
                    _ => self.world.record.push(Record::Refused {
                        when: now,
                        speaker: r,
                        act: u.act,
                    }),
                }
            }
        }
        self.world.advance();
    }

    pub fn run(&mut self, days: u32) {
        for _ in 0..days * self.world.town.parts.len() as u32 {
            self.tick();
        }
    }
}

/// One confident mishearing: the listener's best reading, held more likely than not,
/// was not what was meant.
#[derive(Clone, Debug)]
pub struct Mishearing {
    pub index: usize,
    pub when: When,
    pub speaker: Sym,
    pub listener: Sym,
    pub meant: String,
    pub heard: String,
    pub mass: f32,
    /// With the speaker's way of speaking added to the listener's dictionary, the same
    /// sound decodes to what was meant: the cause is dialect and nothing else.
    pub by_dialect: bool,
}

/// A piece of news followed from mouth to mouth.
#[derive(Clone, Debug)]
pub struct Chain {
    /// Indices into the record, origin first.
    pub hops: Vec<usize>,
    pub origin: Frame,
    pub last: Frame,
}

#[derive(Clone, Debug)]
pub struct Accusation {
    pub index: usize,
    pub accuser: Sym,
    pub accused: Sym,
    /// Did the accused in fact log a lie before this?
    pub true_lie: bool,
    pub proof: Proof,
    pub trust: Vec<Sym>,
    /// Whether anything the accuser saw for themselves is among the grounds.
    pub own_eyes: bool,
}

pub struct Reading<'a> {
    pub sim: &'a Sim,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Census {
    pub deeds: u32,
    pub utterances: u32,
    pub refused: u32,
    pub lies: u32,
    /// Honest unmarked claims, and how many of them were false in the world.
    pub vouched: u32,
    pub vouched_false: u32,
    /// Honest claims marked as someone's or as talk, and how many were false.
    pub hearsay: u32,
    pub hearsay_false: u32,
    /// Claims passed on with «якобы».
    pub doubted: u32,
    pub doubted_false: u32,
    pub caught_by_own_eyes: u32,
    pub caught_by_testimony: u32,
    pub accused_wrongly: u32,
    pub misheard_by_noise: u32,
    pub misheard_by_dialect: u32,
    pub mutated_chains: u32,
}

impl std::ops::AddAssign for Census {
    fn add_assign(&mut self, o: Self) {
        self.deeds += o.deeds;
        self.utterances += o.utterances;
        self.refused += o.refused;
        self.lies += o.lies;
        self.vouched += o.vouched;
        self.vouched_false += o.vouched_false;
        self.hearsay += o.hearsay;
        self.hearsay_false += o.hearsay_false;
        self.doubted += o.doubted;
        self.doubted_false += o.doubted_false;
        self.caught_by_own_eyes += o.caught_by_own_eyes;
        self.caught_by_testimony += o.caught_by_testimony;
        self.accused_wrongly += o.accused_wrongly;
        self.misheard_by_noise += o.misheard_by_noise;
        self.misheard_by_dialect += o.misheard_by_dialect;
        self.mutated_chains += o.mutated_chains;
    }
}

impl Reading<'_> {
    fn town(&self) -> &Town {
        &self.sim.world.town
    }

    fn warrant(&self, index: usize) -> Option<&Warrant> {
        self.sim
            .warrants
            .iter()
            .find(|(i, _)| *i == index)
            .and_then(|(_, w)| w.as_ref())
    }

    pub fn name(&self, s: Sym) -> &str {
        self.town()
            .residents
            .get(&s)
            .map(|r| r.noun.nom.as_str())
            .unwrap_or_else(|| self.town().id(s))
    }

    pub fn say(&self, act: &Act, speaker: Sym, now: When) -> String {
        wording(self.town(), act, speaker, now).unwrap_or_else(|| format!("{act:?}"))
    }

    pub fn mishearings(&self) -> Vec<Mishearing> {
        let town = self.town();
        let mut out = Vec::new();
        for (index, rec) in self.sim.world.record.iter().enumerate() {
            let Record::Speech { when, speaker, act, heard_by, .. } = rec else {
                continue;
            };
            for (listener, seq) in heard_by {
                let mind = &self.sim.minds[listener];
                let Some(best) = mind.heard.get(seq).and_then(|h| h.best()) else {
                    continue;
                };
                if !(best.mass > 0.5) || best.act == *act {
                    continue;
                }
                let Seen::Heard { voice, lattice, .. } = &self.sim.world.logs[listener][*seq as usize].what
                else {
                    continue;
                };
                // «я» only resolves to the speaker when the voice is known.
                let meant = match (act, voice) {
                    (Act::Assert { frame, grade, doubt }, None) if frame.subj == Some(*speaker) => {
                        Act::Assert { frame: Frame { subj: None, ..*frame }, grade: *grade, doubt: *doubt }
                    }
                    _ => *act,
                };
                if best.act == meant {
                    continue;
                }
                let knows: &Vec<DialectProfile> = &town.residents[listener].knows;
                let theirs = town.residents[speaker].dialect;
                // Decoded as the speaker's own way of speaking, is the listener's
                // reading still preferred to what was meant? If not, the listener's
                // certainty came from the difference between the two ways of speaking.
                let by_dialect = !knows.contains(&theirs) && {
                    let own = Lexicon::new(town, &[theirs]);
                    let h = hear(town, &own, lattice, *voice, *when);
                    let mass = |a: &Act| h.readings.iter().find(|r| r.act == *a).map_or(0.0, |r| r.mass);
                    mass(act) > 0.0 && mass(act) >= mass(&best.act)
                };
                out.push(Mishearing {
                    index,
                    when: *when,
                    speaker: *speaker,
                    listener: *listener,
                    meant: self.say(act, *speaker, *when),
                    heard: self.say(&best.act, *speaker, *when),
                    mass: best.mass,
                    by_dialect,
                });
            }
        }
        out
    }

    /// The utterance a retelling was heard from: the record whose sound became the
    /// percept the reteller cites.
    fn source_of(&self, index: usize) -> Option<usize> {
        let Record::Speech { speaker, .. } = &self.sim.world.record[index] else {
            return None;
        };
        let Warrant::Heard(seq) = self.warrant(index)? else {
            return None;
        };
        self.sim.world.record[..index].iter().rposition(|r| {
            matches!(r, Record::Speech { heard_by, .. } if heard_by.contains(&(*speaker, *seq)))
        })
    }

    /// Chains of at least `min` mouths whose last telling differs from the first.
    pub fn mutated_chains(&self, min: usize) -> Vec<Chain> {
        let record = &self.sim.world.record;
        let frame = |i: usize| match &record[i] {
            Record::Speech { act: Act::Assert { frame, .. }, .. } => Some(*frame),
            _ => None,
        };
        let mut retold = vec![false; record.len()];
        for i in 0..record.len() {
            if let Some(s) = self.source_of(i) {
                retold[s] = true;
            }
        }
        let mut out = Vec::new();
        for end in 0..record.len() {
            if retold[end] || frame(end).is_none() {
                continue;
            }
            let mut hops = vec![end];
            while let Some(s) = self.source_of(*hops.last().unwrap()) {
                hops.push(s);
            }
            hops.reverse();
            let (Some(origin), Some(last)) = (frame(hops[0]), frame(end)) else {
                continue;
            };
            // Leaving out the date or a detail is a weakening, not a change of story.
            if hops.len() >= min && !origin.entails(&last) {
                out.push(Chain { hops, origin, last });
            }
        }
        // One chain per first telling: the longest.
        out.sort_by(|a: &Chain, b: &Chain| (a.hops[0], b.hops.len()).cmp(&(b.hops[0], a.hops.len())));
        out.dedup_by_key(|c| c.hops[0]);
        out
    }

    pub fn accusations(&self) -> Vec<Accusation> {
        let town = self.town();
        let record = &self.sim.world.record;
        let mut out: Vec<Accusation> = Vec::new();
        for (index, rec) in record.iter().enumerate() {
            let Record::Speech { speaker, act: Act::Assert { frame, grade: Grade::Direct, .. }, .. } = rec
            else {
                continue;
            };
            let (true, Some(accused), Some(Warrant::Proved(proof))) =
                (frame.pred == town.lie, frame.subj, self.warrant(index))
            else {
                continue;
            };
            if out.iter().any(|a| a.accuser == *speaker && a.accused == accused) {
                continue;
            }
            let true_lie = record[..index].iter().any(|r| {
                matches!(r, Record::Speech { speaker: s, lie: Some(_), .. } if *s == accused)
            });
            let mind = &self.sim.minds[speaker];
            let ctx = Ctx { town, me: *speaker, log: &self.sim.world.logs[speaker], heard: &mind.heard };
            let (trust, own_eyes) = match ctx.check(proof) {
                Ok(j) if matches!(j.formula, Formula::Lied(_)) => (j.trust.into_iter().collect(), j.own_eyes),
                _ => (Vec::new(), false),
            };
            out.push(Accusation {
                index,
                accuser: *speaker,
                accused,
                true_lie,
                proof: proof.clone(),
                trust,
                own_eyes,
            });
        }
        out
    }

    fn clock(&self, t: When) -> String {
        format!("день {} {}", t.day + 1, self.town().parts[t.part as usize].0)
    }

    pub fn line(&self, index: usize) -> String {
        match &self.sim.world.record[index] {
            Record::Speech { when, speaker, to, words, lie, heard_by, .. } => {
                let mut s = format!(
                    "[{}] {} → {}: «{}»{}",
                    self.clock(*when),
                    self.name(*speaker),
                    self.name(*to),
                    words,
                    if lie.is_some() { "  (ложь, записана)" } else { "" }
                );
                for (listener, seq) in heard_by {
                    let best = self.sim.minds[listener].heard.get(seq).and_then(|h| h.best());
                    let heard = match best {
                        Some(r) => format!("«{}» {:.2}", self.say(&r.act, *speaker, *when), r.mass),
                        None => "—".to_string(),
                    };
                    if !heard.starts_with(&format!("«{words}»")) || best.is_some_and(|r| r.mass <= 0.5) {
                        let _ = write!(s, "\n        {} слышит: {}", self.name(*listener), heard);
                    }
                }
                s
            }
            Record::Deed { when, actor, action, thing, done } => format!(
                "[{}] * {} {} {}{}",
                self.clock(*when),
                self.name(*actor),
                self.town().id(*action),
                thing.map_or("", |t| self.town().id(t)),
                if *done { "" } else { " (не вышло)" }
            ),
            Record::Moment { when, weather, .. } => format!(
                "[{}] {}",
                self.clock(*when),
                weather.iter().map(|w| self.town().id(*w)).collect::<Vec<_>>().join(" ")
            ),
            Record::Refused { when, speaker, act } => format!(
                "[{}] ! отказано {}: {}",
                self.clock(*when),
                self.name(*speaker),
                self.say(act, *speaker, *when)
            ),
        }
    }

    /// Was this so, in the world as it actually went?
    pub fn holds(&self, f: &Frame) -> bool {
        let town = self.town();
        let record = &self.sim.world.record;
        let found = if f.pred == town.at {
            record.iter().any(|r| match r {
                Record::Moment { when, at, .. } => {
                    f.when.is_none_or(|t| t == *when)
                        && at.iter().any(|(who, place)| {
                            f.subj.is_none_or(|s| s == *who) && f.place.is_none_or(|p| p == *place)
                        })
                }
                _ => false,
            })
        } else if f.pred == town.lie {
            record.iter().any(|r| {
                matches!(r, Record::Speech { speaker, lie: Some(_), .. } if f.subj.is_none_or(|s| s == *speaker))
            })
        } else if town.weather.contains_key(&f.pred) {
            record.iter().any(|r| {
                matches!(r, Record::Moment { when, weather, .. }
                    if f.when.is_none_or(|t| t == *when) && weather.contains(&f.pred))
            })
        } else {
            let Some(a) = town.actions.get(&f.pred) else {
                return false;
            };
            record.iter().any(|r| match r {
                Record::Deed { when, actor, action, thing, done } => {
                    let th = thing.and_then(|t| town.things.get(&t));
                    let (obj, obl) = a.slots(th.map(|t| t.kind));
                    *action == f.pred
                        && f.subj.is_none_or(|s| s == *actor)
                        && f.when.is_none_or(|t| t == *when)
                        && f.obj.is_none_or(|o| Some(o) == obj)
                        && f.obl.is_none_or(|o| Some(o) == obl)
                        && f.place.is_none_or(|p| match th {
                            Some(t) => t.at == p,
                            None => self.sim.world.record.iter().any(|m| {
                                matches!(m, Record::Moment { when: w, at, .. } if w == when && at.contains(&(*actor, p)))
                            }),
                        })
                        && (*done || f.aspect == crate::russian::VerbalAspect::Imperfective)
                }
                _ => false,
            })
        };
        found == f.positive
    }

    /// Counts over one run, for adding up across seeds.
    pub fn census(&self) -> Census {
        let record = &self.sim.world.record;
        let mut c = Census::default();
        for (i, r) in record.iter().enumerate() {
            match r {
                Record::Deed { .. } => c.deeds += 1,
                Record::Refused { .. } => c.refused += 1,
                Record::Moment { .. } => {}
                Record::Speech { act, lie, .. } => {
                    c.utterances += 1;
                    if lie.is_some() {
                        c.lies += 1;
                        continue;
                    }
                    if let Act::Assert { frame, grade, doubt } = act {
                        let truth = self.holds(frame);
                        match (grade, doubt, self.warrant(i)) {
                            (Grade::Direct, false, Some(Warrant::Proved(_))) if frame.pred == self.town().lie => {}
                            (Grade::Direct, false, _) => {
                                c.vouched += 1;
                                c.vouched_false += !truth as u32;
                            }
                            (_, false, _) => {
                                c.hearsay += 1;
                                c.hearsay_false += !truth as u32;
                            }
                            (_, true, _) => {
                                c.doubted += 1;
                                c.doubted_false += !truth as u32;
                            }
                        }
                    }
                }
            }
        }
        for a in self.accusations() {
            match (a.true_lie, a.own_eyes) {
                (false, _) => c.accused_wrongly += 1,
                (true, false) => c.caught_by_testimony += 1,
                (true, true) => c.caught_by_own_eyes += 1,
            }
        }
        for m in self.mishearings() {
            if m.by_dialect {
                c.misheard_by_dialect += 1;
            } else {
                c.misheard_by_noise += 1;
            }
        }
        c.mutated_chains = self.mutated_chains(2).len() as u32;
        c
    }

    pub fn transcript(&self) -> String {
        (0..self.sim.world.record.len())
            .map(|i| self.line(i))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn proof_text(&self, proof: &Proof, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth);
        let town = self.town();
        let f = |frame: &Frame| {
            let act = Act::Assert { frame: *frame, grade: Grade::Direct, doubt: false };
            wording(town, &act, Sym(u32::MAX), When { day: frame.when.map_or(0, |t| t.day), part: 0 })
                .unwrap_or_else(|| format!("{frame:?}"))
        };
        let _ = match proof {
            Proof::Saw(seq, frame) => writeln!(out, "{pad}видел сам (восприятие {seq}): «{}»", f(frame)),
            Proof::Told(seq, frame) => writeln!(out, "{pad}сказали в лицо (восприятие {seq}): «{}»", f(frame)),
            Proof::Loss { before, after, .. } => {
                writeln!(out, "{pad}убыль между восприятиями {before} и {after}")
            }
            Proof::Present(p) => {
                let r = writeln!(out, "{pad}кто делал, тот там и был:");
                self.proof_text(p, depth + 1, out);
                r
            }
            Proof::Elsewhere(p, claim) => {
                let r = writeln!(out, "{pad}был в другом месте, значит не «{}»:", f(claim));
                self.proof_text(p, depth + 1, out);
                r
            }
            Proof::Access { present, event } => {
                let r = writeln!(out, "{pad}мог(ла) видеть «{}», потому что:", f(event));
                self.proof_text(present, depth + 1, out);
                r
            }
            Proof::WouldKnow { access, fact } => {
                let r = writeln!(out, "{pad}знал(а), кто это сделал:");
                self.proof_text(access, depth + 1, out);
                self.proof_text(fact, depth + 1, out);
                r
            }
            Proof::FalseAlibi { claim, against } => {
                let r = writeln!(out, "{pad}ложное алиби (сказано в восприятии {claim}); против него:");
                for p in against {
                    self.proof_text(p, depth + 1, out);
                }
                r
            }
            Proof::FeignedIgnorance { asked, reply, knew } => {
                let r = writeln!(out, "{pad}спросил ({asked}), ответ «не знаю» ({reply}), а знал(а):");
                self.proof_text(knew, depth + 1, out);
                r
            }
        };
    }

    /// The three things a reader looks for, each with the lines that show it.
    pub fn report(&self) -> String {
        let mut s = String::new();
        let record = &self.sim.world.record;
        let speeches = record.iter().filter(|r| matches!(r, Record::Speech { .. })).count();
        let lies = record
            .iter()
            .filter(|r| matches!(r, Record::Speech { lie: Some(_), .. }))
            .count();
        let refused = record.iter().filter(|r| matches!(r, Record::Refused { .. })).count();
        let deeds = record.iter().filter(|r| matches!(r, Record::Deed { .. })).count();
        let _ = writeln!(
            s,
            "{}: {deeds} дел, {speeches} реплик, из них {lies} записанных лжей; {refused} отказов.\n",
            self.town().name
        );
        let chains = self.mutated_chains(2);
        let _ = writeln!(s, "== Слухи, изменившиеся по дороге: {} ==", chains.len());
        for c in chains.iter().take(6) {
            // The first telling, each telling where the story changed, and the last.
            let frame = |i: usize| match &record[i] {
                Record::Speech { act: Act::Assert { frame, .. }, .. } => Some(Frame { when: None, ..*frame }),
                _ => None,
            };
            let _ = writeln!(s, "({} пересказов)", c.hops.len() - 1);
            for (k, i) in c.hops.iter().enumerate() {
                let changed = k > 0 && frame(*i) != frame(c.hops[k - 1]);
                if changed && k > 1 {
                    let _ = writeln!(s, "{}", self.line(c.hops[k - 1]));
                }
                if k == 0 || changed || k + 1 == c.hops.len() {
                    let _ = writeln!(s, "{}", self.line(*i));
                }
            }
            let _ = writeln!(s);
        }
        let _ = writeln!(s, "== Записанная ложь ==");
        for (i, r) in record.iter().enumerate() {
            if matches!(r, Record::Speech { lie: Some(_), .. }) {
                let _ = writeln!(s, "{}\n{}", self.line(i.saturating_sub(1)), self.line(i));
            }
        }
        let thefts: Vec<String> = record
            .iter()
            .filter_map(|r| match r {
                Record::Deed { when, actor, action, thing, done: true }
                    if self.town().actions[action]
                        .shame
                        .is_some_and(|rule| self.town().whose(rule, Some(*actor), *thing)) =>
                {
                    Some(format!("{} {} {}", self.clock(*when), self.name(*actor), self.town().id(thing.unwrap_or(*action))))
                }
                _ => None,
            })
            .collect();
        let _ = writeln!(s, "\n== Постыдные дела: {} ==\n{}\n", thefts.len(), thefts.join("\n"));
        let acc = self.accusations();
        let _ = writeln!(s, "== Уличённые во лжи: {} ==", acc.len());
        for a in &acc {
            let _ = writeln!(
                s,
                "{}\n  {} уличает {}; на самом деле лгал(а): {}; опирается на слова: {}",
                self.line(a.index),
                self.name(a.accuser),
                self.name(a.accused),
                if a.true_lie { "да" } else { "НЕТ" },
                a.trust.iter().map(|t| self.name(*t)).collect::<Vec<_>>().join(", "),
            );
            self.proof_text(&a.proof, 2, &mut s);
        }
        let mis = self.mishearings();
        let dialect: Vec<&Mishearing> = mis.iter().filter(|m| m.by_dialect).collect();
        let _ = writeln!(
            s,
            "\n== Уверенные ослышки: {}, из них от говора: {} ==",
            mis.len(),
            dialect.len()
        );
        for m in dialect.iter().take(8) {
            let _ = writeln!(
                s,
                "[{}] {} сказал(а) «{}», {} услышал(а) «{}» ({:.2})",
                self.clock(m.when),
                self.name(m.speaker),
                m.meant,
                self.name(m.listener),
                m.heard,
                m.mass
            );
        }
        s
    }
}
