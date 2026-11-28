//! Which claims follow from which. This is `Gorodok.Lexicon.Entails` in
//! `lean/Gorodok/Lexicon.lean`, where it is proved sound against a world of
//! event records. `tests/weakening_table.rs` compares this function with the
//! table Lean emits, on every pair of claims over two predicates and two names.

/// The seven slots of a claim. An absent slot says nothing.
#[derive(Debug)]
pub struct Slots<'a, P, E> {
    pub subject: Option<&'a E>,
    pub predicate: &'a P,
    pub perfective: bool,
    pub object: Option<&'a E>,
    pub instrument: Option<&'a E>,
    pub place: Option<&'a E>,
    pub positive: bool,
}

fn fits<E: PartialEq>(claim: Option<&E>, other: Option<&E>) -> bool {
    claim.is_none() || claim == other
}

/// `general` says no more than `specific` about any event.
fn covers<P: PartialEq, E: PartialEq>(specific: &Slots<P, E>, general: &Slots<P, E>) -> bool {
    general.predicate == specific.predicate
        && fits(general.subject, specific.subject)
        && fits(general.object, specific.object)
        && fits(general.instrument, specific.instrument)
        && fits(general.place, specific.place)
        && (!general.perfective || specific.perfective)
}

/// `q` is true whenever `p` is. Dropping a slot or the claim of completion
/// weakens a positive claim and strengthens a negative one.
pub fn entails<P: PartialEq, E: PartialEq>(p: &Slots<P, E>, q: &Slots<P, E>) -> bool {
    p.positive == q.positive && if p.positive { covers(p, q) } else { covers(q, p) }
}

/// Two claims can entail a common claim only if this holds. For positive
/// claims it is also sufficient: both entail the bare imperfective.
pub fn may_share_a_consequence<P: PartialEq, E: PartialEq>(
    p: &Slots<P, E>,
    q: &Slots<P, E>,
) -> bool {
    p.positive == q.positive && p.predicate == q.predicate
}
