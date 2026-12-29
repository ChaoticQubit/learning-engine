use contract::StudyCards;

/// The most cards one request gives, so more may wait than it says.
pub(crate) const MOST_ASKED_FOR: u32 = 200;
/// The most lamps the trail has room for.
const LAMPS: usize = 6;
const COUNTED: [&str; 12] = [
    "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven",
    "Twelve",
];

/// What Today says about the questions that are due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walk {
    pub title: String,
    pub note: Option<String>,
    /// The number on each lamp of the trail.
    pub lamps: Vec<String>,
}

/// One stop for each question that waits.
pub fn walk(cards: &StudyCards) -> Walk {
    let due = cards.cards.len();
    Walk {
        title: title(due),
        note: (cards.left_out > 0).then(|| format!("{} cannot be read.", cards.left_out)),
        lamps: lamps(due),
    }
}

fn title(due: usize) -> String {
    match due {
        0 => "Nothing is due".to_owned(),
        1 => "One stop today".to_owned(),
        due if due < MOST_ASKED_FOR as usize => format!("{} stops today", counted(due)),
        due => format!("{due} or more stops today"),
    }
}

/// A number above 0, in words while it is small.
pub(crate) fn counted(number: usize) -> String {
    match COUNTED.get(number.wrapping_sub(1)) {
        Some(word) => (*word).to_owned(),
        None => number.to_string(),
    }
}

fn lamps(due: usize) -> Vec<String> {
    let mut lamps: Vec<String> = (1..=due.min(LAMPS)).map(|n| n.to_string()).collect();
    if due > LAMPS {
        lamps[LAMPS - 1] = format!("+{}", due - (LAMPS - 1));
    }
    lamps
}
