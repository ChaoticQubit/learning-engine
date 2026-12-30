use std::collections::BTreeSet;

use contract::BookId;
use dioxus::prelude::*;

use crate::book::choice::Choice;

const TICKS: &str = "practise-ticks";
const ROUND: &str = "practise-round";

/// What was chosen to practise, kept while the learner goes from screen to
/// screen and over a reload.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Practice {
    /// What is ticked on the screen for picking.
    pub(crate) ticks: Signal<Choice>,
    /// What the round being studied is made of.
    round: Signal<Choice>,
    /// The books opened on the screen for picking.
    pub(crate) opened: Signal<BTreeSet<BookId>>,
}

impl Practice {
    pub(crate) fn tick(mut self, change: impl FnOnce(&mut Choice)) {
        change(&mut self.ticks.write());
        keep(TICKS, &self.ticks.peek());
    }

    /// Makes `choice` the one a round is studied on.
    pub(crate) fn choose(mut self, choice: Choice) {
        keep(ROUND, &choice);
        self.round.set(choice);
    }

    pub(crate) fn chosen(self) -> Choice {
        self.round.peek().clone()
    }
}

pub(crate) fn use_practice_provider() {
    let ticks = use_signal(|| kept(TICKS));
    let round = use_signal(|| kept(ROUND));
    let opened = use_signal(|| ticks.peek().books().into_iter().collect());
    use_context_provider(|| Practice {
        ticks,
        round,
        opened,
    });
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok()?
}

fn kept(name: &str) -> Choice {
    let text = storage().and_then(|storage| storage.get_item(name).ok()?);
    text.map_or_else(Choice::default, |text| Choice::read(&text))
}

fn keep(name: &str, choice: &Choice) {
    if let Some(storage) = storage() {
        drop(storage.set_item(name, &choice.kept()));
    }
}
