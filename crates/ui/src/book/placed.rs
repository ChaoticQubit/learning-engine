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

fn holder(outline: &Outline, card: &QuestionCard) -> Option<usize> {
    let quote = card.quotes.first()?;
    let place = Place {
        page: quote.page,
        character: quote.range.start(),
    };
    outline
        .sections()
        .iter()
        .rposition(|section| section.start <= place && section.end.is_none_or(|end| place < end))
}
