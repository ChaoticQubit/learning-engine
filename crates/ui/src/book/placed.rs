use std::collections::BTreeMap;

use contract::{Place, QuestionCard, QuestionState};

use crate::book::outline::Outline;
use crate::questions::listing::{Row, rows};

/// The questions of a book, each under the deepest section holding the start
/// of its first quote.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    under: BTreeMap<usize, Vec<Row>>,
    all: Vec<Row>,
}

impl Placed {
    /// Those of section `at` itself, or with `None` all of the book.
    pub fn under(&self, at: Option<usize>) -> &[Row] {
        match at {
            None => &self.all,
            Some(at) => self.under.get(&at).map_or(&[], Vec::as_slice),
        }
    }
}

/// Only what is asked or paused is listed, as the counts take no other.
pub fn placed(outline: &Outline, cards: &[QuestionCard]) -> Placed {
    let asked: Vec<QuestionCard> = cards
        .iter()
        .filter(|card| matches!(card.state, QuestionState::Active | QuestionState::Suspended))
        .cloned()
        .collect();
    let all = rows(&asked, &[], &[]);
    let mut under: BTreeMap<usize, Vec<Row>> = BTreeMap::new();
    for row in &all {
        if let Some(at) = holder(outline, &row.card) {
            under.entry(at).or_default().push(row.clone());
        }
    }
    Placed { under, all }
}

/// Goes down from the top as the server does when it counts: at each level the
/// last section that starts at or before the question, and not before the
/// section it is in.
fn holder(outline: &Outline, card: &QuestionCard) -> Option<usize> {
    let quote = card.quotes.first()?;
    let place = Place {
        page: quote.page,
        character: quote.range.start(),
    };
    let mut found: Option<(Place, usize)> = None;
    loop {
        let below = outline.children(found.map(|(_, at)| at)).iter();
        let starts = below.filter_map(|&at| Some((outline.section(at)?.start, at)));
        let floor = found.map(|(start, _)| start);
        let next = starts
            .filter(|&(start, _)| start <= place && floor.is_none_or(|floor| start >= floor))
            .max();
        if next.is_none() {
            return found.map(|(_, at)| at);
        }
        found = next;
    }
}
