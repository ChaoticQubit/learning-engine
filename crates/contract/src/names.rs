use uuid::Uuid;

use crate::id::BookId;

/// What a fact says was done.
pub const ANSWERED: &str = "answered";

/// The kinds of the topics that practice is about.
pub mod topic {
    pub const BOOK: &str = "book";
    pub const CHAPTER: &str = "chapter";
    pub const SECTION: &str = "section";
    pub const QUESTION: &str = "question";
    pub const ROUND: &str = "round";
}

/// The names of the labels of a fact. `PRACTICE` and `TYPE` are also details of
/// an entry `answered`.
pub mod label {
    pub const WHAT: &str = "what";
    pub const PRACTICE: &str = "practice";
    pub const TYPE: &str = "type";
    pub const RESULT: &str = "result";
    pub const CHANGE: &str = "change";
}

/// The names of the numbers of a fact, which are also details of the entries.
pub mod number {
    pub const ACTIVE_MS: &str = "active-ms";
    pub const SOLUTION_MS: &str = "solution-ms";
}

/// How an answer went.
pub mod result {
    pub const RIGHT: &str = "right";
    pub const GUESS: &str = "guess";
    pub const PARTLY: &str = "partly";
    pub const WRONG: &str = "wrong";
    pub const UNKNOWN: &str = "unknown";
}

/// A change of mind between the first pick and the reply.
pub mod change {
    pub const RIGHT_TO_WRONG: &str = "right-to-wrong";
    pub const WRONG_TO_RIGHT: &str = "wrong-to-right";
}

/// The kinds of practice, the value of `label::PRACTICE` of an entry.
pub mod practice {
    pub const DUE: &str = "due";
    pub const CHOSEN: &str = "chosen";
    pub const MARKED: &str = "marked";
}

/// The help that was opened, the value of `detail::HELP`.
pub mod help {
    pub const PASSAGE: &str = "passage";
}

/// How a round ended, the value of `detail::ENDED`.
pub mod ended {
    pub const FINISHED: &str = "finished";
    pub const LEFT: &str = "left";
}

/// The details of an entry that other code reads.
pub mod detail {
    use uuid::Uuid;

    use crate::details::{Detail, Details};
    use crate::id::AnswerId;

    /// The id of the answer, on `answered` and `solution-left`.
    pub const ANSWER: &str = "answer";
    /// The index of the option picked first, on `answered`.
    pub const FIRST_PICK: &str = "first-pick";
    /// Whether the reply was given as a guess, on `answered`.
    pub const GUESS: &str = "guess";
    /// Whether the reply was "I do not know", on `answered`.
    pub const UNKNOWN: &str = "unknown";
    /// The time to the first key or press, on `answered`.
    pub const FIRST_MS: &str = "first-ms";
    /// The time the answer sends as `taken_ms`, on `answered`.
    pub const CLOCK_MS: &str = "clock-ms";
    /// The index of the option taken, on `answer-picked` and `answer-changed`.
    pub const OPTION: &str = "option";
    /// How many picks came before this one, counted from 1.
    pub const ORDER: &str = "order";
    /// How often a typed answer was changed, on `answer-changed`.
    pub const CHANGES: &str = "changes";
    /// Which help, on `help-opened`.
    pub const HELP: &str = "help";
    /// The place in the round counted from 1, on `question-shown`.
    pub const PLACE: &str = "place";
    /// How many questions: of the round on `round-started`, finished ones on
    /// `round-ended`.
    pub const COUNT: &str = "count";
    /// How a round ended, on `round-ended`.
    pub const ENDED: &str = "ended";
    /// The length meant, on the entries of the focus clock.
    pub const PLANNED_MS: &str = "planned-ms";
    /// The length that ran, pauses left out, on the entries of the focus clock.
    pub const REAL_MS: &str = "real-ms";

    pub fn answer(details: &Details) -> Option<AnswerId> {
        let named = details.values().iter();
        let found = named.into_iter().find(|(name, _)| name.as_str() == ANSWER);
        match found {
            Some((_, Detail::Text(text))) => Uuid::parse_str(text).ok().map(AnswerId::from_uuid),
            _ => None,
        }
    }
}

/// The topic of a chapter or section: that of the entry at `number`, counted
/// from 0, in the list of sections of `book`.
pub fn section_topic(book: BookId, number: u32) -> Uuid {
    let step = u128::from(number) + 1;
    Uuid::from_u128(book.uuid().as_u128().wrapping_add(step))
}
