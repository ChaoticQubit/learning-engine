mod card;
mod fact;

use std::collections::BTreeMap;

use contract::{Label, Timestamp, Topic, UtcOffset, kind};
use gateway_analytics::NewFact;
use testkit::samples;

const LEAP_DAY: i64 = 1_709_164_800_000;

fn label(name: &str) -> Label {
    Label::new(name).expect("a fair label")
}

fn book(number: u128) -> Topic {
    Topic {
        kind: label("book"),
        id: samples::id::<kind::Book>(number).uuid(),
    }
}

/// An answer due today, about book 1, at noon UTC of 2024-02-29.
fn parts() -> NewFact {
    NewFact {
        id: samples::id(1),
        scope: samples::scope(1),
        at: Timestamp::from_millis(LEAP_DAY + 12 * 3_600_000),
        offset: UtcOffset::new(0).expect("fair"),
        what: label("answered"),
        practice: label("due"),
        about: vec![book(1)],
        labels: BTreeMap::from([(label("type"), label("choice"))]),
        numbers: BTreeMap::from([(label("active-ms"), 4000)]),
    }
}
