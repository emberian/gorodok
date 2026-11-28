//! The state of a town and what each body registers of it. Residents never see this
//! state; `step` turns it into percepts, and percepts are all a mind is given.
use super::speech::Act;
use super::{Party, Sex, Sym, Town, When};
use crate::phoneme::{BandAttenuation, PhonemeLattice};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Figure {
    Known(Sym),
    /// Seen, but not well enough to say who.
    Someone(Sex),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Seen {
    /// A look around: who is where, among the places in view, and what the things
    /// here hold. `surveyed` lists the places lit well enough that anyone there
    /// would have been recognized, so that absence from them is itself seen.
    Scene {
        present: Vec<(Figure, Sym)>,
        surveyed: Vec<Sym>,
        things: Vec<(Sym, Vec<(Sym, i64)>)>,
        /// What I have on me.
        carrying: Vec<(Sym, i64)>,
    },
    Deed {
        at: Sym,
        actor: Figure,
        action: Sym,
        thing: Option<Sym>,
        done: bool,
    },
    Weather {
        id: Sym,
        on: bool,
    },
    Heard {
        /// Who the listener takes the speaker to be, if they can tell.
        voice: Option<Sym>,
        addressed: bool,
        lattice: PhonemeLattice,
    },
    /// What I myself just meant to say.
    Spoke {
        act: Act,
        to: Sym,
    },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Percept {
    pub seq: u32,
    pub when: When,
    pub place: Sym,
    pub what: Seen,
}

/// Ground truth kept for the reader of a run. No mind is ever handed one.
#[derive(Clone, PartialEq, Debug)]
pub enum Record {
    Deed {
        when: When,
        actor: Sym,
        action: Sym,
        thing: Option<Sym>,
        done: bool,
    },
    Speech {
        when: When,
        speaker: Sym,
        to: Sym,
        act: Act,
        words: String,
        /// The anchor of a logged lie, if the speaker knew this to be false or unfounded.
        lie: Option<u32>,
        /// Each body in earshot, with the sequence number of its percept.
        heard_by: Vec<(Sym, u32)>,
    },
    Refused {
        when: When,
        speaker: Sym,
        act: Act,
    },
    /// Where everybody was, and what the weather was doing, in one part of a day.
    Moment {
        when: When,
        at: Vec<(Sym, Sym)>,
        weather: Vec<Sym>,
    },
}

pub struct World {
    pub town: Arc<Town>,
    pub now: When,
    pub at: BTreeMap<Sym, Sym>,
    pub holds: BTreeMap<(Sym, Sym), i64>,
    pub weather: BTreeSet<Sym>,
    pub logs: BTreeMap<Sym, Vec<Percept>>,
    pub record: Vec<Record>,
    rng: u64,
}

pub fn draw(state: &mut u64) -> f32 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (((z ^ (z >> 31)) >> 40) as f32) / ((1u32 << 24) as f32)
}

pub fn pick<T: Copy>(state: &mut u64, weighted: &[(T, f32)]) -> Option<T> {
    let total: f32 = weighted.iter().map(|x| x.1.max(0.0)).sum();
    if !(total > 0.0) {
        return None;
    }
    let mut x = draw(state) * total;
    for (item, w) in weighted {
        x -= w.max(0.0);
        if x <= 0.0 {
            return Some(*item);
        }
    }
    weighted.last().map(|x| x.0)
}

impl Town {
    /// Light at a place in a part of the day. A public fact: it depends on the file only.
    pub fn light(&self, place: Sym, part: u8) -> f32 {
        let p = &self.places[&place];
        let day = self.parts[part as usize].1;
        if p.indoor {
            day.max(p.lamp)
        } else {
            day
        }
    }

    /// How clearly `from` shows what is at `to`: 1 in the same place, the sightline's
    /// own clarity across a link, 0 where there is no line of sight.
    pub fn clarity(&self, from: Sym, to: Sym) -> f32 {
        if from == to {
            1.0
        } else {
            self.link(from, to).map_or(0.0, |l| l.sight)
        }
    }
}

impl World {
    pub fn new(town: Arc<Town>, seed: u64) -> Self {
        let mut w = World {
            now: When { day: 0, part: 0 },
            at: BTreeMap::new(),
            holds: BTreeMap::new(),
            weather: BTreeSet::new(),
            logs: town.residents.keys().map(|r| (*r, Vec::new())).collect(),
            record: Vec::new(),
            rng: seed ^ 0x5eed_0fa7,
            town,
        };
        let town = w.town.clone();
        for (r, res) in &town.residents {
            // Everyone starts where the first part of their day usually finds them.
            let home = res.routine[0]
                .iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|x| x.0)
                .expect("a routine names at least one place");
            w.at.insert(*r, home);
        }
        for (t, thing) in &town.things {
            for (q, n) in &thing.holds {
                w.holds.insert((*t, *q), *n);
            }
        }
        w
    }

    pub fn random(&mut self) -> f32 {
        draw(&mut self.rng)
    }

    fn note(&mut self, who: Sym, what: Seen) -> u32 {
        let (when, place) = (self.now, self.at[&who]);
        let log = self.logs.get_mut(&who).unwrap();
        let seq = log.len() as u32;
        log.push(Percept {
            seq,
            when,
            place,
            what,
        });
        seq
    }

    fn figure(&self, viewer: Sym, of: Sym) -> Option<Figure> {
        let (from, to) = (self.at[&viewer], self.at[&of]);
        let light = self.town.light(to, self.now.part) * self.town.clarity(from, to);
        if light >= self.town.recognize_light {
            Some(Figure::Known(of))
        } else if light >= self.town.see_light {
            Some(Figure::Someone(self.town.residents[&of].sex))
        } else {
            None
        }
    }

    /// Weather turns; everyone outdoors, or within earshot of it, registers the change.
    pub fn turn_weather(&mut self) {
        let town = self.town.clone();
        for (id, w) in &town.weather {
            let on = self.weather.contains(id);
            let flip = self.random() < if on { w.stop } else { w.start };
            if flip {
                if on {
                    self.weather.remove(id);
                } else {
                    self.weather.insert(*id);
                }
            }
            let on = self.weather.contains(id);
            if flip || on {
                for r in town.residents.keys() {
                    if !town.places[&self.at[r]].indoor {
                        self.note(*r, Seen::Weather { id: *id, on });
                    }
                }
            }
        }
    }

    /// Fish come into nets by themselves.
    pub fn grow(&mut self) {
        let town = self.town.clone();
        for (t, thing) in &town.things {
            for (q, chance) in &thing.gains {
                let have = *self.holds.get(&(*t, *q)).unwrap_or(&0);
                if self.random() < *chance && thing.room.is_none_or(|r| have < r) {
                    self.holds.insert((*t, *q), have + 1);
                }
            }
        }
    }

    pub fn move_to(&mut self, who: Sym, to: Sym) {
        if self.town.places.contains_key(&to) {
            self.at.insert(who, to);
        }
    }

    /// Everyone looks around.
    pub fn look(&mut self) {
        let town = self.town.clone();
        self.record.push(Record::Moment {
            when: self.now,
            at: self.at.iter().map(|(r, p)| (*r, *p)).collect(),
            weather: self.weather.iter().copied().collect(),
        });
        for viewer in town.residents.keys() {
            let here = self.at[viewer];
            let mut present = Vec::new();
            for other in town.residents.keys() {
                if other != viewer && town.sees(here, self.at[other]) {
                    if let Some(f) = self.figure(*viewer, *other) {
                        present.push((f, self.at[other]));
                    }
                }
            }
            let surveyed: Vec<Sym> = town
                .places
                .keys()
                .copied()
                .filter(|p| {
                    town.light(*p, self.now.part) * town.clarity(here, *p) >= town.recognize_light
                })
                .collect();
            let mut things = Vec::new();
            if town.light(here, self.now.part) >= town.see_light {
                for (t, thing) in &town.things {
                    if thing.at == here {
                        let holds: Vec<(Sym, i64)> = self
                            .holds
                            .iter()
                            .filter(|((h, _), _)| h == t)
                            .map(|((_, q), n)| (*q, *n))
                            .collect();
                        things.push((*t, holds));
                    }
                }
            }
            let carrying: Vec<(Sym, i64)> = self
                .holds
                .iter()
                .filter(|((h, _), _)| h == viewer)
                .map(|((_, q), n)| (*q, *n))
                .collect();
            self.note(
                *viewer,
                Seen::Scene {
                    present,
                    surveyed,
                    things,
                    carrying,
                },
            );
        }
    }

    fn party(&self, actor: Sym, thing: Option<Sym>, p: &Party) -> Option<Sym> {
        match p {
            Party::Actor => Some(actor),
            Party::Thing => thing,
        }
    }

    /// A body tries an action on a thing where it stands. The deed succeeds if the
    /// action's needs are met; otherwise it is an attempt, and looks like one.
    pub fn attempt(&mut self, actor: Sym, action: Sym, thing: Option<Sym>) {
        let town = self.town.clone();
        let Some(a) = town.actions.get(&action) else {
            return;
        };
        let here = self.at[&actor];
        match thing.map(|t| town.things.get(&t)) {
            None if a.kinds().is_empty() => {}
            Some(Some(th)) if th.at == here && a.kinds().contains(&th.kind) => {}
            _ => return,
        }
        let amount = |w: &Self, party: &Party, q: Sym| {
            w.party(actor, thing, party)
                .map_or(0, |h| *w.holds.get(&(h, q)).unwrap_or(&0))
        };
        let done = a.needs.iter().all(|n| {
            let have = amount(self, &n.of, n.quantity);
            n.min.is_none_or(|m| have >= m) && n.max.is_none_or(|m| have <= m)
        }) && a
            .moves
            .iter()
            .all(|m| m.from.as_ref().is_none_or(|f| amount(self, f, m.quantity) >= m.n));
        if done {
            for m in &a.moves {
                for (party, sign) in [(&m.from, -1), (&m.to, 1)] {
                    if let Some(h) = party.as_ref().and_then(|p| self.party(actor, thing, p)) {
                        *self.holds.entry((h, m.quantity)).or_insert(0) += sign * m.n;
                    }
                }
            }
        }
        self.record.push(Record::Deed {
            when: self.now,
            actor,
            action,
            thing,
            done,
        });
        for viewer in town.residents.keys() {
            let figure = if *viewer == actor {
                Some(Figure::Known(actor))
            } else if town.sees(self.at[viewer], here) {
                self.figure(*viewer, actor)
            } else {
                None
            };
            if let Some(actor) = figure {
                self.note(
                    *viewer,
                    Seen::Deed {
                        at: here,
                        actor,
                        action,
                        thing,
                        done,
                    },
                );
            }
        }
    }

    /// The acoustic path from one place to a listener in another.
    pub fn channel(&self, from: Sym, to: Sym) -> Option<BandAttenuation> {
        let loss = if from == to {
            0.0
        } else {
            self.town.link(from, to)?.loss_db
        };
        let place = &self.town.places[&to];
        let mut noise = place.noise_db;
        if !place.indoor {
            for id in &self.weather {
                noise += self.town.weather[id].noise_db;
            }
        }
        Some(BandAttenuation {
            low_loss_db: loss * 0.9,
            mid_loss_db: loss,
            high_loss_db: loss * 1.1,
            ambient_noise_db: noise,
        })
    }

    /// Sound leaves the speaker's mouth; each body in earshot receives its own draw
    /// of the channel between them.
    pub fn speak(
        &mut self,
        speaker: Sym,
        to: Sym,
        act: Act,
        words: String,
        lie: Option<u32>,
    ) {
        let town = self.town.clone();
        let source = super::speech::utter(&town, &words, town.residents[&speaker].dialect);
        let here = self.at[&speaker];
        let mut heard_by = Vec::new();
        self.note(speaker, Seen::Spoke { act, to });
        for listener in town.residents.keys() {
            if *listener == speaker {
                continue;
            }
            let there = self.at[listener];
            let Some(channel) = self.channel(here, there) else {
                continue;
            };
            let seed = (self.random() * 16_777_216.0) as u64 ^ ((listener.0 as u64) << 32);
            let lattice = source.transmit_sampled(channel, seed, None);
            // Close by, a neighbour's voice is known; from further off only a face tells.
            let voice = (here == there
                || matches!(self.figure(*listener, speaker), Some(Figure::Known(_))))
            .then_some(speaker);
            let seq = self.note(
                *listener,
                Seen::Heard {
                    voice,
                    addressed: *listener == to && here == there,
                    lattice,
                },
            );
            heard_by.push((*listener, seq));
        }
        self.record.push(Record::Speech {
            when: self.now,
            speaker,
            to,
            act,
            words,
            lie,
            heard_by,
        });
    }

    pub fn advance(&mut self) {
        self.now.part += 1;
        if self.now.part as usize == self.town.parts.len() {
            self.now = When {
                day: self.now.day + 1,
                part: 0,
            };
        }
    }
}
