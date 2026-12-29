use contract::Help;
use dioxus::prelude::*;
use js_sys::Date;

/// The try at the question being asked: since when, and whether it is a guess.
/// Keys and buttons send the same.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Attempt {
    since: Signal<f64>,
    guessing: Signal<bool>,
}

pub(crate) fn use_attempt() -> Attempt {
    Attempt {
        since: use_signal(Date::now),
        guessing: use_signal(|| false),
    }
}

impl Attempt {
    /// A question appears.
    pub(crate) fn begin(mut self) {
        self.since.set(Date::now());
        self.guessing.set(false);
    }

    pub(crate) fn is_guess(self) -> bool {
        (self.guessing)()
    }

    pub(crate) fn guess(mut self, guessing: bool) {
        self.guessing.set(guessing);
    }

    pub(crate) fn help(self) -> Help {
        if *self.guessing.peek() {
            Help::Used
        } else {
            Help::None
        }
    }

    pub(crate) fn taken_ms(self) -> u32 {
        (Date::now() - *self.since.peek()).clamp(0.0, f64::from(u32::MAX)) as u32
    }
}
