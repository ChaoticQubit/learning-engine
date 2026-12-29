use contract::StudyCards;

/// The most cards one request gives, so more may wait than it says.
pub(crate) const MOST_ASKED_FOR: u32 = 200;

/// How many questions wait, in words.
pub fn waiting(cards: &StudyCards) -> String {
    let due = match cards.cards.len() {
        0 => "Nothing is due.".to_owned(),
        1 => "1 question waits.".to_owned(),
        count if count < MOST_ASKED_FOR as usize => format!("{count} questions wait."),
        count => format!("{count} or more questions wait."),
    };
    match cards.left_out {
        0 => due,
        unread => format!("{due} {unread} cannot be read."),
    }
}
