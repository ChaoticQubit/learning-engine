use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use contract::{
    Card, Cell, Column, Day, FactId, Filter, Label, Measure, Scope, Shape, Table, Timestamp, Top,
    Topic, Unit,
};
use gateway_analytics::{Analytics, AnalyticsError, CardRefused, Fact, measure_for};

const QUESTIONS: &str = "questions";
const TIME: &str = "time";
const ACTIVE: &str = "active-ms";
const DAY: &str = "day";
const PRACTICE: &str = "practice";
const QUESTION: &str = "question";
const BOOK: &str = "book";
const TYPE: &str = "type";
const RESULT: &str = "result";
const LAPSES: &str = "lapses";
const DAYS_IN_A_ROW: &str = "days-in-a-row";

mod history;

type Facts = BTreeMap<(Scope, FactId), Fact>;

/// What one row of a table stands for, one value for each split.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Day(Day),
    Label(Option<Label>),
    Topic(Option<Topic>),
}

/// A tiny engine that keeps its facts in memory: how many questions, and
/// their active time, lapses and days in a row, by day, practice, question, book,
/// type and result.
#[derive(Default)]
pub struct MemoryAnalytics {
    facts: Mutex<Facts>,
}

impl MemoryAnalytics {
    fn facts(&self) -> MutexGuard<'_, Facts> {
        self.facts.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl MemoryAnalytics {
    /// The facts of the learner, by id.
    pub fn held(&self, scope: &Scope) -> Vec<Fact> {
        let facts = self.facts();
        let own = facts.iter().filter(|((owner, _), _)| owner == scope);
        own.map(|(_, fact)| fact.clone()).collect()
    }
}

#[async_trait]
impl Analytics for MemoryAnalytics {
    async fn take(&self, facts: &[Fact]) -> Result<(), AnalyticsError> {
        let mut held = self.facts();
        for fact in facts {
            held.insert((fact.scope(), fact.id()), fact.clone());
        }
        Ok(())
    }

    async fn forget(&self, scope: &Scope) -> Result<(), AnalyticsError> {
        self.facts().retain(|(held, _), _| held != scope);
        Ok(())
    }

    fn catalogue(&self) -> Vec<Measure> {
        let measure = |id, unit, splits: &[&str]| {
            Some(Measure {
                id: Label::new(id).ok()?,
                unit,
                splits: splits
                    .iter()
                    .filter_map(|split| Label::new(*split).ok())
                    .collect(),
                shapes: vec![Shape::Figure, Shape::Bars],
            })
        };
        let all = [DAY, PRACTICE, QUESTION, BOOK, TYPE, RESULT];
        [
            (QUESTIONS, Unit::Count, &all[..]),
            (TIME, Unit::Milliseconds, &all),
            (LAPSES, Unit::Count, &all),
            (DAYS_IN_A_ROW, Unit::Count, &[]),
        ]
        .into_iter()
        .filter_map(|(id, unit, splits)| measure(id, unit, splits))
        .collect()
    }

    async fn ask(
        &self,
        scope: &Scope,
        cards: &[Card],
    ) -> Result<Vec<Result<Table, CardRefused>>, AnalyticsError> {
        let catalogue = self.catalogue();
        let facts = self.facts();
        let mine = || facts.values().filter(|fact| fact.scope() == *scope);
        let answer = |(place, card): (usize, &Card)| {
            let measure = measure_for(&catalogue, place, card)?;
            if !card.filters().iter().all(reads) {
                return Err(CardRefused::UnfitFilter);
            }
            let counted = |fact: &&Fact| counts(fact, card);
            match measure.id.as_str() {
                DAYS_IN_A_ROW => history::run(measure, card, &mine().collect::<Vec<_>>()),
                LAPSES => {
                    let lapses = history::lapses(mine().collect()).into_iter();
                    table(measure, card, lapses.filter(counted))
                }
                _ => table(measure, card, mine().filter(counted)),
            }
        };
        Ok(cards.iter().enumerate().map(answer).collect())
    }
}

/// Whether a row of the split can hold the value of the filter.
fn reads(filter: &Filter) -> bool {
    let Filter { split, value } = filter;
    match (split.as_str(), value) {
        (DAY, Cell::Day(_)) => true,
        (BOOK | QUESTION, Cell::Topic(topic)) => topic.kind == *split,
        (PRACTICE | TYPE | RESULT, Cell::Label(_)) => true,
        (BOOK | QUESTION | PRACTICE | TYPE | RESULT, Cell::Nothing) => true,
        _ => false,
    }
}

fn keeps(fact: &Fact, card: &Card) -> bool {
    let passes = |filter: &Filter| group(&filter.split, fact).cell() == filter.value;
    card.filters().iter().all(passes)
}

fn counts(fact: &Fact, card: &Card) -> bool {
    fact.within(card.period()) && keeps(fact, card)
}

fn table<'a>(
    measure: &Measure,
    card: &Card,
    facts: impl Iterator<Item = &'a Fact>,
) -> Result<Table, CardRefused> {
    let mut sums = BTreeMap::<Vec<Group>, (i64, Timestamp)>::new();
    for fact in facts {
        let key = card.splits().iter().map(|split| group(split, fact));
        let (sum, newest) = sums.entry(key.collect()).or_insert((0, fact.at()));
        *sum += amount(measure, fact);
        *newest = fact.at().max(*newest);
    }
    let split = |name: &Label| Column::split(name.clone());
    let value = Column::value(measure.id.clone(), measure.unit);
    let columns = card.splits().iter().map(split).chain([value]).collect();
    let mut rows: Vec<_> = sums.into_iter().collect();
    let found = rows.len();
    match card.top() {
        Some(Top::Most(most)) => {
            rows.sort_by_key(|&(_, (sum, _))| Reverse(sum));
            rows.truncate(most.get());
        }
        Some(Top::Last(last)) => {
            rows.sort_by_key(|&(_, (_, newest))| Reverse(newest));
            rows.truncate(last.get());
        }
        None => {}
    }
    let rows = rows.into_iter().map(row).collect();
    let refused = |_| CardRefused::TooManyRows;
    let table = Table::new(columns, rows).map_err(refused)?;
    table.out_of(found).map_err(refused)
}

fn group(split: &Label, fact: &Fact) -> Group {
    match split.as_str() {
        DAY => Group::Day(fact.day()),
        BOOK | QUESTION => {
            let mut about = fact.about().iter();
            Group::Topic(about.find(|topic| topic.kind == *split).cloned())
        }
        _ => Group::Label(fact.label(split).cloned()),
    }
}

impl Group {
    fn cell(self) -> Cell {
        match self {
            Self::Day(day) => Cell::Day(day),
            Self::Label(label) => label.map_or(Cell::Nothing, Cell::Label),
            Self::Topic(topic) => topic.map_or(Cell::Nothing, Cell::Topic),
        }
    }
}

fn amount(measure: &Measure, fact: &Fact) -> i64 {
    match measure.unit {
        Unit::Milliseconds => Label::new(ACTIVE)
            .ok()
            .and_then(|name| fact.number(&name))
            .unwrap_or_default(),
        _ => 1,
    }
}

fn row((key, (sum, _)): (Vec<Group>, (i64, Timestamp))) -> Vec<Cell> {
    key.into_iter()
        .map(Group::cell)
        .chain([Cell::Number(sum)])
        .collect()
}
