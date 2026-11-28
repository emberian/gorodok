//! `weakening::entails` against the relation Lean computes, on every pair.
use gorodok::weakening::{entails, Slots};
use std::collections::{BTreeMap, BTreeSet};

struct Claim {
    positive: bool,
    subject: Option<char>,
    predicate: char,
    perfective: bool,
    object: Option<char>,
    instrument: Option<char>,
    place: Option<char>,
}

fn claim(code: &str) -> Claim {
    let c: Vec<char> = code.chars().collect();
    assert_eq!(c.len(), 7, "{code}");
    let name = |x: char| (x != '_').then_some(x);
    Claim {
        positive: c[0] == '+',
        subject: name(c[1]),
        predicate: c[2],
        perfective: c[3] == 'p',
        object: name(c[4]),
        instrument: name(c[5]),
        place: name(c[6]),
    }
}

fn slots(c: &Claim) -> Slots<'_, char, char> {
    Slots {
        subject: c.subject.as_ref(),
        predicate: &c.predicate,
        perfective: c.perfective,
        object: c.object.as_ref(),
        instrument: c.instrument.as_ref(),
        place: c.place.as_ref(),
        positive: c.positive,
    }
}

#[test]
fn rust_entailment_is_the_lean_relation_on_every_pair() {
    let table = include_str!("../fixtures/weakening/table.txt");
    let rows: BTreeMap<&str, BTreeSet<&str>> = table
        .lines()
        .map(|line| {
            let mut codes = line.split(' ');
            (codes.next().unwrap(), codes.collect())
        })
        .collect();
    // 2 polarities, 3 subjects, 2 predicates, 2 aspects, 3 objects, 3 instruments, 3 places.
    assert_eq!(rows.len(), 648);
    let mut pairs = 0;
    let mut related = 0;
    for (p, consequences) in &rows {
        assert!(consequences.iter().all(|q| rows.contains_key(q)));
        for q in rows.keys() {
            let rust = entails(&slots(&claim(p)), &slots(&claim(q)));
            assert_eq!(rust, consequences.contains(q), "{p} entails {q}");
            pairs += 1;
            related += rust as u32;
        }
    }
    println!("{pairs} pairs compared, {related} related");
}

/// A relation that treats negation like assertion disagrees with the table.
#[test]
fn dropping_a_slot_under_negation_is_not_entailed() {
    let heard = claim("-aPpb__");
    let wider = claim("-aPp___");
    let weaker_aspect = claim("-aPib__");
    assert!(!entails(&slots(&heard), &slots(&wider)));
    assert!(!entails(&slots(&heard), &slots(&weaker_aspect)));
    assert!(entails(&slots(&wider), &slots(&heard)));
    assert!(entails(&slots(&weaker_aspect), &slots(&heard)));
}
