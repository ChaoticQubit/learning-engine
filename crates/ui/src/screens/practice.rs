use dioxus::prelude::*;

use crate::book::choice::Choice;

const ROUND: &str = "practise-round";

/// What was chosen to practise, kept while the learner goes from screen to
/// screen and over a reload.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Practice {
    /// What the round being studied is made of.
    round: Signal<Choice>,
}

impl Practice {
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
    let round = use_signal(|| kept(ROUND));
    use_context_provider(|| Practice { round });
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
