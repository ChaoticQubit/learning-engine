use std::sync::LazyLock;

use contract::Label;
use contract::names::{ANSWERED, label, number};
use gateway_analytics::Fact;

pub(crate) static PRACTICE: LazyLock<Label> = LazyLock::new(|| word(label::PRACTICE));
pub(crate) static TYPE: LazyLock<Label> = LazyLock::new(|| word(label::TYPE));
pub(crate) static RESULT: LazyLock<Label> = LazyLock::new(|| word(label::RESULT));
pub(crate) static CHANGE: LazyLock<Label> = LazyLock::new(|| word(label::CHANGE));
static ACTIVE: LazyLock<Label> = LazyLock::new(|| word(number::ACTIVE_MS));
static SOLUTION: LazyLock<Label> = LazyLock::new(|| word(number::SOLUTION_MS));

fn word(name: &str) -> Label {
    Label::new(name).expect("a word of the engine is a label")
}

pub(crate) fn answered(fact: &Fact) -> bool {
    fact.what().as_str() == ANSWERED
}

/// The result of an answer. A guess that was right is `guess`, not `right`.
pub(crate) fn result(fact: &Fact) -> Option<&str> {
    let given = fact.label(&RESULT).filter(|_| answered(fact));
    given.map(Label::as_str)
}

/// The time the learner was on the question, if it was taken.
pub(crate) fn active(fact: &Fact) -> Option<i64> {
    fact.number(&ACTIVE).filter(|&time| time > 0)
}

/// The time spent in all, or nothing for a fact without a time.
pub(crate) fn practised(fact: &Fact) -> Option<i64> {
    let spent = |name| fact.number(name).unwrap_or(0);
    Some(spent(&ACTIVE) + spent(&SOLUTION)).filter(|&time| time > 0)
}
