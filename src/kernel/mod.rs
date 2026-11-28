//! A town as data. Places, links, kinds of things, quantities, actions with their
//! preconditions and effects, weather, residents and every word they can say are read
//! from one file. Nothing in this module names a particular town, object or deed.
//!
//! The file is the common ground of the residents: the language, the geography and the
//! laws of action. The state of the world is not in it, and no resident ever reads the
//! state: each one has only its own percept log (`world::Percept`).
pub mod logic;
pub mod mind;
pub mod run;
pub mod speech;
pub mod world;

use crate::russian::{DialectProfile, VerbalAspect};
use serde::Deserialize;
use std::collections::BTreeMap;

/// An interned identifier from the town file.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Sym(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct When {
    pub day: u32,
    pub part: u8,
}

/// What a clause says. Every optional slot may be left out, which weakens a positive
/// claim and strengthens a negative one (`entails`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Frame {
    pub subj: Option<Sym>,
    pub pred: Sym,
    pub aspect: VerbalAspect,
    pub obj: Option<Sym>,
    pub obl: Option<Sym>,
    pub place: Option<Sym>,
    pub when: Option<When>,
    pub positive: bool,
}

impl Frame {
    /// Does the truth of `self` guarantee the truth of `other`?
    /// A completed deed entails the attempt; a named actor entails "somebody".
    /// Under negation both directions flip.
    pub fn entails(&self, other: &Frame) -> bool {
        // The seven slots the old engine also has go through the one relation that
        // is checked against the Lean table (`crate::weakening`, `Gorodok.Lexicon`).
        fn slots(f: &Frame) -> crate::weakening::Slots<'_, Sym, Sym> {
            crate::weakening::Slots {
                subject: f.subj.as_ref(),
                predicate: &f.pred,
                perfective: f.aspect == VerbalAspect::Perfective,
                object: f.obj.as_ref(),
                instrument: f.obl.as_ref(),
                place: f.place.as_ref(),
                positive: f.positive,
            }
        }
        // The date is an eighth slot and obeys the same rule: leaving it out says less
        // when affirming and more when denying.
        let (specific, general) = if self.positive { (self, other) } else { (other, self) };
        crate::weakening::entails(&slots(self), &slots(other))
            && (general.when.is_none() || general.when == specific.when)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sex {
    M,
    F,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NounForms {
    pub nom: String,
    #[serde(default)]
    pub acc: Option<String>,
    #[serde(default)]
    pub gen: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PastForms {
    pub m: String,
    pub f: String,
    pub pl: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct VerbForms {
    pub ipf: PastForms,
    #[serde(default)]
    pub pf: Option<PastForms>,
}

#[derive(Clone, Debug, Deserialize)]
struct DayPartSpec {
    id: String,
    word: String,
    light: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct TownSpec {
    name: String,
    dayparts: Vec<DayPartSpec>,
    /// Light needed to tell who a figure is, and to see that anything is there at all.
    recognize_light: f32,
    see_light: f32,
    /// Prior weight of a reading the laws of the town do not afford.
    implausible: f32,
    /// Level of ordinary speech at the mouth, dB above the quiet-room reference.
    voice_db: f32,
    talk_rounds: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct WordsSpec {
    i: String,
    says: String,
    they_say: String,
    allegedly: String,
    who: String,
    r#where: String,
    dunno: String,
    again: String,
    today: String,
    yesterday: String,
    be: PastForms,
    be_neg: PastForms,
    lie: PastForms,
}

#[derive(Clone, Debug, Deserialize)]
struct PlaceSpec {
    id: String,
    nom: String,
    /// The whole locative phrase, preposition included.
    loc: String,
    indoor: bool,
    noise_db: f32,
    #[serde(default)]
    lamp: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct LinkSpec {
    a: String,
    b: String,
    loss_db: f32,
    /// How clearly one end shows the other: 0 for none, 1 for as good as being there.
    #[serde(default)]
    sight: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct NounSpec {
    id: String,
    #[serde(flatten)]
    noun: NounForms,
}

#[derive(Clone, Debug, Deserialize)]
struct ThingSpec {
    id: String,
    kind: String,
    at: String,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    holds: BTreeMap<String, i64>,
    /// Chance per part of the day that one more of a quantity turns up in it by
    /// itself (fish in a net), and the most it will hold.
    #[serde(default)]
    gains: BTreeMap<String, f32>,
    #[serde(default)]
    room: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
struct ObliqueSpec {
    /// Preposition and the case it governs, e.g. "из" + gen.
    prep: String,
    case: String,
    kinds: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Party {
    Actor,
    /// The thing the deed is done to or with.
    Thing,
}

#[derive(Clone, Debug, Deserialize)]
struct NeedSpec {
    of: Party,
    quantity: String,
    #[serde(default)]
    min: Option<i64>,
    #[serde(default)]
    max: Option<i64>,
}

/// A quantity passes from one party to another. With no `from` it comes into being;
/// with no `to` it is used up. A quantity that is only ever moved is conserved.
#[derive(Clone, Debug, Deserialize)]
struct MoveSpec {
    quantity: String,
    #[serde(default)]
    from: Option<Party>,
    #[serde(default)]
    to: Option<Party>,
    n: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Whose {
    Any,
    Own,
    Others,
}

#[derive(Clone, Debug, Deserialize)]
struct UrgeSpec {
    weight: f32,
    #[serde(default)]
    r#trait: Option<String>,
    #[serde(default = "any")]
    whose: Whose,
}
fn any() -> Whose {
    Whose::Any
}

#[derive(Clone, Debug, Deserialize)]
struct ActionSpec {
    id: String,
    verb: VerbForms,
    /// A fixed direct object, such as the stuff that is taken.
    #[serde(default)]
    object: Option<String>,
    /// Or: the thing itself is the direct object, and these are the kinds it may be.
    #[serde(default)]
    object_kinds: Vec<String>,
    /// Or: the thing is named in a prepositional phrase.
    #[serde(default)]
    oblique: Option<ObliqueSpec>,
    #[serde(default)]
    needs: Vec<NeedSpec>,
    #[serde(default)]
    moves: Vec<MoveSpec>,
    urges: Vec<UrgeSpec>,
    /// How much an ordinary instance is worth telling, and a shameful one.
    #[serde(default)]
    news: f32,
    #[serde(default)]
    scandal: f32,
    /// Whose thing makes the deed one the actor would rather nobody knew of.
    #[serde(default)]
    shame: Option<Whose>,
}

#[derive(Clone, Debug, Deserialize)]
struct WeatherSpec {
    id: String,
    /// Impersonal clause, e.g. "шёл дождь".
    ipf: String,
    start: f32,
    stop: f32,
    noise_db: f32,
    #[serde(default)]
    news: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct ResidentSpec {
    id: String,
    #[serde(flatten)]
    noun: NounForms,
    sex: Sex,
    dialect: String,
    #[serde(default)]
    knows_dialects: Vec<String>,
    #[serde(default)]
    traits: BTreeMap<String, f32>,
    /// For each day part, the places this person is drawn to, with weights.
    routine: BTreeMap<String, BTreeMap<String, f32>>,
}

#[derive(Clone, Debug, Deserialize)]
struct FileSpec {
    town: TownSpec,
    words: WordsSpec,
    place: Vec<PlaceSpec>,
    #[serde(default)]
    link: Vec<LinkSpec>,
    #[serde(default)]
    kind: Vec<NounSpec>,
    #[serde(default)]
    quantity: Vec<NounSpec>,
    #[serde(default)]
    thing: Vec<ThingSpec>,
    #[serde(default)]
    action: Vec<ActionSpec>,
    #[serde(default)]
    weather: Vec<WeatherSpec>,
    resident: Vec<ResidentSpec>,
}

#[derive(Clone, Debug)]
pub struct Place {
    pub nom: String,
    pub loc: String,
    pub indoor: bool,
    pub noise_db: f32,
    pub lamp: f32,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub a: Sym,
    pub b: Sym,
    pub loss_db: f32,
    pub sight: f32,
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub kind: Sym,
    pub at: Sym,
    pub owner: Option<Sym>,
    pub holds: Vec<(Sym, i64)>,
    pub gains: Vec<(Sym, f32)>,
    pub room: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Oblique {
    pub prep: String,
    pub genitive: bool,
    pub kinds: Vec<Sym>,
}

#[derive(Clone, Debug)]
pub struct Need {
    pub of: Party,
    pub quantity: Sym,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Move {
    pub quantity: Sym,
    pub from: Option<Party>,
    pub to: Option<Party>,
    pub n: i64,
}

#[derive(Clone, Debug)]
pub struct Urge {
    pub weight: f32,
    pub r#trait: Option<String>,
    pub whose: Whose,
}

impl Action {
    /// The kinds of thing this deed can be done to.
    pub fn kinds(&self) -> &[Sym] {
        match &self.oblique {
            Some(o) => &o.kinds,
            None => &self.object_kinds,
        }
    }

    /// How a deed on a thing of this kind fills the object and oblique slots of a clause.
    pub fn slots(&self, kind: Option<Sym>) -> (Option<Sym>, Option<Sym>) {
        match (&self.oblique, kind) {
            (Some(_), k) => (self.object, k),
            (None, Some(k)) if self.object_kinds.contains(&k) => (Some(k), None),
            _ => (self.object, None),
        }
    }

    /// The kind of thing a clause's slots name, if it names one.
    pub fn kind_in(&self, obj: Option<Sym>, obl: Option<Sym>) -> Option<Sym> {
        match &self.oblique {
            Some(_) => obl,
            None => obj.filter(|k| self.object_kinds.contains(k)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Action {
    pub verb: VerbForms,
    pub object: Option<Sym>,
    pub object_kinds: Vec<Sym>,
    pub oblique: Option<Oblique>,
    pub needs: Vec<Need>,
    pub moves: Vec<Move>,
    pub urges: Vec<Urge>,
    pub news: f32,
    pub scandal: f32,
    pub shame: Option<Whose>,
}

#[derive(Clone, Debug)]
pub struct Weather {
    pub ipf: String,
    pub start: f32,
    pub stop: f32,
    pub noise_db: f32,
    pub news: f32,
}

#[derive(Clone, Debug)]
pub struct Resident {
    pub noun: NounForms,
    pub sex: Sex,
    pub dialect: DialectProfile,
    /// The ways of speaking this person can decode: their own, and any others listed.
    pub knows: Vec<DialectProfile>,
    pub traits: BTreeMap<String, f32>,
    pub routine: Vec<Vec<(Sym, f32)>>,
}

#[derive(Clone, Debug)]
pub struct Words {
    pub i: String,
    pub says: String,
    pub they_say: String,
    pub allegedly: String,
    pub who: String,
    pub where_: String,
    pub dunno: String,
    pub again: String,
    pub today: String,
    pub yesterday: String,
    pub be: PastForms,
    pub be_neg: PastForms,
    pub lie: PastForms,
}

/// The compiled town. Maps are keyed by `Sym`; `ids[sym]` is the name in the file.
#[derive(Clone, Debug)]
pub struct Town {
    pub name: String,
    pub ids: Vec<String>,
    pub parts: Vec<(String, f32)>,
    pub recognize_light: f32,
    pub see_light: f32,
    pub implausible: f32,
    pub voice_db: f32,
    pub talk_rounds: u32,
    pub words: Words,
    pub places: BTreeMap<Sym, Place>,
    pub links: Vec<Link>,
    pub nouns: BTreeMap<Sym, NounForms>,
    pub things: BTreeMap<Sym, Thing>,
    pub actions: BTreeMap<Sym, Action>,
    pub weather: BTreeMap<Sym, Weather>,
    pub residents: BTreeMap<Sym, Resident>,
    /// Built-in predicates every town has: being somewhere, and lying.
    pub at: Sym,
    pub lie: Sym,
}

#[derive(Debug)]
pub struct TownError(pub String);
impl std::fmt::Display for TownError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for TownError {}

fn dialect(name: &str) -> Result<DialectProfile, TownError> {
    Ok(match name {
        "moscow" => DialectProfile::MoscowStandard,
        "north" => DialectProfile::NorthernOkanje,
        "south" => DialectProfile::SouthernGfricative,
        other => return Err(TownError(format!("unknown dialect {other}"))),
    })
}

impl Town {
    pub fn parse(text: &str) -> Result<Self, TownError> {
        let spec: FileSpec = toml::from_str(text).map_err(|e| TownError(e.to_string()))?;
        let mut ids: Vec<String> = Vec::new();
        let mut index: BTreeMap<String, Sym> = BTreeMap::new();
        let mut intern = |id: &str, fresh: bool| -> Result<Sym, TownError> {
            match (index.get(id), fresh) {
                (Some(_), true) => Err(TownError(format!("{id} is defined twice"))),
                (Some(s), false) => Ok(*s),
                (None, true) => {
                    let s = Sym(ids.len() as u32);
                    ids.push(id.to_string());
                    index.insert(id.to_string(), s);
                    Ok(s)
                }
                (None, false) => Err(TownError(format!("{id} is not defined"))),
            }
        };
        let at = intern("@at", true)?;
        let lie = intern("@lie", true)?;
        for p in &spec.place {
            intern(&p.id, true)?;
        }
        for n in spec.kind.iter().chain(&spec.quantity) {
            intern(&n.id, true)?;
        }
        for r in &spec.resident {
            intern(&r.id, true)?;
        }
        for t in &spec.thing {
            intern(&t.id, true)?;
        }
        for a in &spec.action {
            intern(&a.id, true)?;
        }
        for w in &spec.weather {
            intern(&w.id, true)?;
        }
        let mut places = BTreeMap::new();
        for p in &spec.place {
            places.insert(
                intern(&p.id, false)?,
                Place {
                    nom: p.nom.clone(),
                    loc: p.loc.clone(),
                    indoor: p.indoor,
                    noise_db: p.noise_db,
                    lamp: p.lamp,
                },
            );
        }
        let mut links = Vec::new();
        for l in &spec.link {
            let (a, b) = (intern(&l.a, false)?, intern(&l.b, false)?);
            if !places.contains_key(&a) || !places.contains_key(&b) {
                return Err(TownError(format!("link {}-{} must join places", l.a, l.b)));
            }
            links.push(Link {
                a,
                b,
                loss_db: l.loss_db,
                sight: l.sight,
            });
        }
        let mut nouns = BTreeMap::new();
        for n in spec.kind.iter().chain(&spec.quantity) {
            nouns.insert(intern(&n.id, false)?, n.noun.clone());
        }
        let quantities: Vec<Sym> = spec
            .quantity
            .iter()
            .map(|q| intern(&q.id, false))
            .collect::<Result<_, _>>()?;
        let quantity = |intern: &mut dyn FnMut(&str, bool) -> Result<Sym, TownError>,
                        id: &str|
         -> Result<Sym, TownError> {
            let s = intern(id, false)?;
            if quantities.contains(&s) {
                Ok(s)
            } else {
                Err(TownError(format!("{id} is not a quantity")))
            }
        };
        let mut things: BTreeMap<Sym, Thing> = BTreeMap::new();
        for t in &spec.thing {
            let thing = Thing {
                kind: intern(&t.kind, false)?,
                at: intern(&t.at, false)?,
                owner: t.owner.as_deref().map(|o| intern(o, false)).transpose()?,
                holds: t
                    .holds
                    .iter()
                    .map(|(q, n)| Ok((quantity(&mut intern, q)?, *n)))
                    .collect::<Result<_, TownError>>()?,
                gains: t
                    .gains
                    .iter()
                    .map(|(q, n)| Ok((quantity(&mut intern, q)?, *n)))
                    .collect::<Result<_, TownError>>()?,
                room: t.room,
            };
            // A thing is spoken of by its kind and its place, so that pair must be unique.
            if things
                .values()
                .any(|o| o.kind == thing.kind && o.at == thing.at)
            {
                return Err(TownError(format!(
                    "two things of kind {} at {}",
                    t.kind, t.at
                )));
            }
            things.insert(intern(&t.id, false)?, thing);
        }
        let mut actions = BTreeMap::new();
        for a in &spec.action {
            let oblique = match &a.oblique {
                None => None,
                Some(o) => Some(Oblique {
                    prep: o.prep.clone(),
                    genitive: match o.case.as_str() {
                        "gen" => true,
                        "acc" => false,
                        c => return Err(TownError(format!("case {c} is not gen or acc"))),
                    },
                    kinds: o
                        .kinds
                        .iter()
                        .map(|k| intern(k, false))
                        .collect::<Result<_, _>>()?,
                }),
            };
            actions.insert(
                intern(&a.id, false)?,
                Action {
                    verb: a.verb.clone(),
                    object: a.object.as_deref().map(|o| intern(o, false)).transpose()?,
                    object_kinds: a
                        .object_kinds
                        .iter()
                        .map(|k| intern(k, false))
                        .collect::<Result<_, _>>()?,
                    oblique,
                    needs: a
                        .needs
                        .iter()
                        .map(|n| {
                            Ok(Need {
                                of: n.of.clone(),
                                quantity: quantity(&mut intern, &n.quantity)?,
                                min: n.min,
                                max: n.max,
                            })
                        })
                        .collect::<Result<_, TownError>>()?,
                    moves: a
                        .moves
                        .iter()
                        .map(|m| {
                            Ok(Move {
                                quantity: quantity(&mut intern, &m.quantity)?,
                                from: m.from.clone(),
                                to: m.to.clone(),
                                n: m.n,
                            })
                        })
                        .collect::<Result<_, TownError>>()?,
                    urges: a
                        .urges
                        .iter()
                        .map(|u| Urge {
                            weight: u.weight,
                            r#trait: u.r#trait.clone(),
                            whose: u.whose,
                        })
                        .collect(),
                    news: a.news,
                    scandal: a.scandal,
                    shame: a.shame,
                },
            );
        }
        let mut weather = BTreeMap::new();
        for w in &spec.weather {
            weather.insert(
                intern(&w.id, false)?,
                Weather {
                    ipf: w.ipf.clone(),
                    start: w.start,
                    stop: w.stop,
                    noise_db: w.noise_db,
                    news: w.news,
                },
            );
        }
        let parts: Vec<(String, f32)> = spec
            .town
            .dayparts
            .iter()
            .map(|d| (d.word.clone(), d.light))
            .collect();
        let mut residents = BTreeMap::new();
        for r in &spec.resident {
            let own = dialect(&r.dialect)?;
            let mut knows = vec![own];
            for d in &r.knows_dialects {
                let d = dialect(d)?;
                if !knows.contains(&d) {
                    knows.push(d);
                }
            }
            let mut routine = Vec::new();
            for part in &spec.town.dayparts {
                let choices = r.routine.get(&part.id).ok_or_else(|| {
                    TownError(format!("{} has no routine for {}", r.id, part.id))
                })?;
                routine.push(
                    choices
                        .iter()
                        .map(|(p, w)| Ok((intern(p, false)?, *w)))
                        .collect::<Result<Vec<_>, TownError>>()?,
                );
            }
            residents.insert(
                intern(&r.id, false)?,
                Resident {
                    noun: r.noun.clone(),
                    sex: r.sex,
                    dialect: own,
                    knows,
                    traits: r.traits.clone(),
                    routine,
                },
            );
        }
        let w = spec.words;
        let town = Town {
            name: spec.town.name,
            ids,
            parts,
            recognize_light: spec.town.recognize_light,
            see_light: spec.town.see_light,
            implausible: spec.town.implausible,
            voice_db: spec.town.voice_db,
            talk_rounds: spec.town.talk_rounds,
            words: Words {
                i: w.i,
                says: w.says,
                they_say: w.they_say,
                allegedly: w.allegedly,
                who: w.who,
                where_: w.r#where,
                dunno: w.dunno,
                again: w.again,
                today: w.today,
                yesterday: w.yesterday,
                be: w.be,
                be_neg: w.be_neg,
                lie: w.lie,
            },
            places,
            links,
            nouns,
            things,
            actions,
            weather,
            residents,
            at,
            lie,
        };
        speech::check_language(&town)?;
        Ok(town)
    }

    pub fn id(&self, s: Sym) -> &str {
        &self.ids[s.0 as usize]
    }

    pub fn sym(&self, id: &str) -> Option<Sym> {
        self.ids.iter().position(|x| x == id).map(|i| Sym(i as u32))
    }

    /// The one thing of this kind at this place, if any.
    pub fn thing_at(&self, kind: Sym, place: Sym) -> Option<Sym> {
        self.things
            .iter()
            .find(|(_, t)| t.kind == kind && t.at == place)
            .map(|(s, _)| *s)
    }

    /// Sound loss between two places, if sound carries at all. `None` across no link.
    pub fn link(&self, a: Sym, b: Sym) -> Option<&Link> {
        self.links
            .iter()
            .find(|l| (l.a, l.b) == (a, b) || (l.a, l.b) == (b, a))
    }

    pub fn sees(&self, from: Sym, to: Sym) -> bool {
        from == to || self.link(from, to).is_some_and(|l| l.sight > 0.0)
    }

    /// Does this relation hold between a person and the owner of a thing?
    pub fn whose(&self, rule: Whose, who: Option<Sym>, thing: Option<Sym>) -> bool {
        let owner = thing.and_then(|t| self.things.get(&t)).and_then(|t| t.owner);
        match rule {
            Whose::Any => true,
            Whose::Own => owner.is_some() && owner == who,
            Whose::Others => owner.is_some() && owner != who,
        }
    }

    /// Is this clause something the laws of the town allow to be true at all?
    /// A listener uses this as a prior over what a speaker may have meant.
    pub fn afforded(&self, f: &Frame) -> bool {
        let person = |s: Option<Sym>| s.is_none_or(|s| self.residents.contains_key(&s));
        let place = |s: Option<Sym>| s.is_none_or(|s| self.places.contains_key(&s));
        if !person(f.subj) || !place(f.place) {
            return false;
        }
        if f.pred == self.at {
            return f.obj.is_none() && f.obl.is_none();
        }
        if f.pred == self.lie {
            return f.obj.is_none() && f.obl.is_none() && f.place.is_none();
        }
        if self.weather.contains_key(&f.pred) {
            return f.subj.is_none() && f.obj.is_none() && f.obl.is_none() && f.place.is_none();
        }
        let Some(a) = self.actions.get(&f.pred) else {
            return false;
        };
        let object_ok = f.obj.is_none() || f.obj == a.object || a.object_kinds.contains(&f.obj.unwrap());
        let oblique_ok = match (&a.oblique, f.obl) {
            (_, None) => true,
            (None, Some(_)) => false,
            (Some(o), Some(kind)) => o.kinds.contains(&kind),
        };
        if !object_ok || !oblique_ok {
            return false;
        }
        if let (Some(kind), Some(p)) = (a.kind_in(f.obj, f.obl), f.place) {
            if self.thing_at(kind, p).is_none() {
                return false;
            }
        }
        true
    }
}
