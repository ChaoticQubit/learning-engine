use std::sync::LazyLock;

use contract::Label;
use contract::names::{ANSWERED, label};
use gateway_analytics::Fact;

pub(crate) static PRACTICE: LazyLock<Label> = LazyLock::new(|| word(label::PRACTICE));
pub(crate) static TYPE: LazyLock<Label> = LazyLock::new(|| word(label::TYPE));
pub(crate) static RESULT: LazyLock<Label> = LazyLock::new(|| word(label::RESULT));
pub(crate) static CHANGE: LazyLock<Label> = LazyLock::new(|| word(label::CHANGE));

fn word(name: &str) -> Label {
    Label::new(name).expect("a word of the engine is a label")
}

pub(crate) fn answered(fact: &Fact) -> bool {
    fact.what().as_str() == ANSWERED
}
