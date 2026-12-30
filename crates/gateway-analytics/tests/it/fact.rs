use std::collections::BTreeMap;

use contract::{Day, Label, Timestamp, UtcOffset};
use gateway_analytics::{
    Fact, FactError, MOST_LABELS, MOST_NUMBER, MOST_NUMBERS, MOST_TOPICS, NewFact,
};

use crate::{book, label, parts};

fn numbered(count: usize) -> impl Iterator<Item = Label> {
    (0..count).map(|number| label(&format!("n-{number}")))
}

fn refused(change: impl FnOnce(&mut NewFact)) -> Option<FactError> {
    let mut parts = parts();
    change(&mut parts);
    Fact::new(parts).err()
}

#[test]
fn a_fact_keeps_its_parts() {
    let fact = Fact::new(parts()).expect("fair");

    assert_eq!(NewFact::from(fact.clone()), parts());
    assert_eq!((fact.id(), fact.scope()), (parts().id, parts().scope));
    assert_eq!((fact.at(), fact.offset()), (parts().at, parts().offset));
    assert_eq!(fact.about(), parts().about);
    assert_eq!(fact.number(&label("active-ms")), Some(4000));
    assert_eq!(fact.number(&label("changes")), None);
}

#[test]
fn what_and_practice_are_read_as_labels() {
    let fact = Fact::new(parts()).expect("fair");
    let read = |name| fact.label(&label(name)).map(Label::as_str);

    assert_eq!(read("what"), Some("answered"));
    assert_eq!(read("practice"), Some("due"));
    assert_eq!(read("type"), Some("choice"));
    assert_eq!(read("result"), None);
    assert_eq!(
        (fact.what(), fact.practice()),
        (&label("answered"), &label("due"))
    );
}

#[test]
fn a_fact_is_on_the_learners_day() {
    let mut late = parts();
    late.offset = UtcOffset::new(14 * 60).expect("fair");

    assert_eq!(
        Fact::new(late).map(|fact| fact.day()),
        Ok(Day::new(2024, 3, 1).expect("real"))
    );
    assert_eq!(
        refused(|parts| parts.at = Timestamp::from_millis(i64::MAX)),
        Some(FactError::NoSuchDay)
    );
}

#[test]
fn a_fact_holds_its_limits() {
    let about = |count| move |parts: &mut NewFact| parts.about = vec![book(1); count];
    let labels = |count| {
        move |parts: &mut NewFact| {
            parts.labels = numbered(count).map(|name| (name, label("x"))).collect();
        }
    };
    let numbers = |count| {
        move |parts: &mut NewFact| {
            parts.numbers = numbered(count).map(|name| (name, 0)).collect();
        }
    };

    assert_eq!(refused(about(MOST_TOPICS)), None);
    assert_eq!(
        refused(about(MOST_TOPICS + 1)),
        Some(FactError::TooManyTopics)
    );
    assert_eq!(refused(labels(MOST_LABELS)), None);
    assert_eq!(
        refused(labels(MOST_LABELS + 1)),
        Some(FactError::TooManyLabels)
    );
    assert_eq!(refused(numbers(MOST_NUMBERS)), None);
    assert_eq!(
        refused(numbers(MOST_NUMBERS + 1)),
        Some(FactError::TooManyNumbers)
    );
}

#[test]
fn a_number_is_from_nothing_to_the_most() {
    let number =
        |value| move |parts: &mut NewFact| parts.numbers = BTreeMap::from([(label("n"), value)]);

    assert_eq!(refused(number(0)), None);
    assert_eq!(refused(number(MOST_NUMBER)), None);
    for value in [-1, MOST_NUMBER + 1, i64::MIN, i64::MAX] {
        assert_eq!(refused(number(value)), Some(FactError::NumberOutOfRange));
    }
}

#[test]
fn a_label_cannot_take_the_name_of_what_or_practice() {
    for name in ["what", "practice"] {
        let found = refused(|parts| parts.labels = BTreeMap::from([(label(name), label("x"))]));

        assert_eq!(found, Some(FactError::ReservedLabel), "{name}");
    }
}
