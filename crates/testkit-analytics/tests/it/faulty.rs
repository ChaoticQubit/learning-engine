use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use contract::{
    Card, Cell, Column, Day, FactId, Filter, Measure, Period, Scope, Table, Timestamp, Top, Unit,
    UtcOffset,
};
use gateway_analytics::{Analytics, AnalyticsError, CardRefused, Fact, MOST_CARDS, NewFact};
use testkit::samples;
use testkit_analytics::MemoryAnalytics;
use testkit_shared::topic;

/// The one thing a `Faulty` engine gets wrong.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fault {
    CountsTwice,
    KeepsTheOlder,
    DropsAnEarlierMoment,
    MixesLearners,
    MixesTenants,
    ForgetsNothing,
    ForgetsEveryone,
    RemembersForgottenIds,
    UsesUtcDays,
    DropsTheFirstDay,
    DropsTheLastDay,
    IgnoresTopics,
    IgnoresLabels,
    KeepsOnlyTheFirstFilter,
    RefusesAllTogether,
    AnswersAnUnknownMeasure,
    AnswersAnUnknownSplit,
    AnswersAnyNumberOfCards,
    NamesAWrongUnit,
    AnswersNothing,
    AddsARowToNothing,
    RefusesEverySplit,
    KeepsTheLaterMoment,
    NamesTheNextDay,
    SharesThePeriodOfTheFirstCard,
    DropsTheSecondSplit,
    IgnoresTop,
    TakesTheLargestForTheLast,
    CountsOnlyTheRowsGiven,
    BreaksTiesBackwards,
    CutsAfterTheRowLimit,
    AnswersAnUnfitFilter,
    CutsTheHistoryAtThePeriod,
    HidesAnswersByTheFilters,
    LooksBackForEveryMeasure,
    TakesNoQuestionForOne,
}

type Key = (Scope, FactId);

#[derive(Default)]
struct Seen {
    held: BTreeSet<Key>,
    forgotten: BTreeSet<Key>,
    latest: Option<Timestamp>,
    moments: BTreeMap<Key, Timestamp>,
    copies: u128,
    facts: BTreeMap<Key, Fact>,
}

pub(crate) struct Faulty {
    real: MemoryAnalytics,
    fault: Fault,
    seen: Mutex<Seen>,
}

impl Faulty {
    pub(crate) fn new(fault: Fault) -> Self {
        Self {
            real: MemoryAnalytics::default(),
            fault,
            seen: Mutex::default(),
        }
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn scope(&self, scope: Scope) -> Scope {
        let one = samples::scope(1);
        match self.fault {
            Fault::MixesLearners => Scope {
                learner: one.learner,
                ..scope
            },
            Fault::MixesTenants => Scope {
                tenant: one.tenant,
                ..scope
            },
            _ => scope,
        }
    }

    fn taken(&self, fact: &Fact) -> Option<Fact> {
        let mut seen = self.seen();
        let key = (fact.scope(), fact.id());
        let known = !seen.held.insert(key);
        let mut parts = NewFact::from(fact.clone());
        parts.scope = self.scope(parts.scope);
        match self.fault {
            Fault::CountsTwice => {
                seen.copies += 1;
                parts.id = samples::id(1000 + seen.copies);
            }
            Fault::KeepsTheOlder if known => return None,
            Fault::RemembersForgottenIds if seen.forgotten.contains(&key) => return None,
            Fault::DropsAnEarlierMoment if seen.latest > Some(parts.at) => return None,
            Fault::KeepsTheLaterMoment if seen.moments.get(&key) > Some(&parts.at) => return None,
            Fault::UsesUtcDays => parts.offset = UtcOffset::new(0).ok()?,
            Fault::TakesNoQuestionForOne => parts.about.push(topic("question", 1)),
            _ => {}
        }
        seen.latest = seen.latest.max(Some(parts.at));
        seen.moments.insert(key, parts.at);
        let fact = Fact::new(parts).ok()?;
        seen.facts.insert(key, fact.clone());
        Some(fact)
    }

    fn asked(&self, card: &Card, first: Period) -> Card {
        let filters = card.filters().iter();
        let filters = match self.fault {
            Fault::IgnoresTopics => filters
                .filter(|filter| !holds_a(filter, |value| matches!(value, Cell::Topic(_))))
                .cloned()
                .collect(),
            Fault::IgnoresLabels => filters
                .filter(|filter| !holds_a(filter, |value| matches!(value, Cell::Label(_))))
                .cloned()
                .collect(),
            Fault::KeepsOnlyTheFirstFilter => filters.take(1).cloned().collect(),
            _ => card.filters().to_vec(),
        };
        let measure = card.measure().clone();
        let splits = match self.fault {
            Fault::DropsTheSecondSplit => card.splits().iter().take(1).cloned().collect(),
            _ => card.splits().to_vec(),
        };
        let period = match self.fault {
            Fault::SharesThePeriodOfTheFirstCard => first,
            _ => self.period(card.period()),
        };
        let asked = Card::new(measure, splits, period, filters).unwrap_or_else(|_| card.clone());
        match (self.fault, card.top()) {
            (Fault::IgnoresTop | Fault::CutsAfterTheRowLimit, _) | (_, None) => asked,
            (Fault::TakesTheLargestForTheLast, Some(Top::Last(rows))) => {
                asked.with_top(Top::Most(rows))
            }
            (_, Some(top)) => asked.with_top(top),
        }
    }

    fn period(&self, period: Period) -> Period {
        let (first, last) = (period.first(), period.last());
        let shorter = match self.fault {
            Fault::DropsTheFirstDay => Period::new(after(first), last),
            Fault::DropsTheLastDay => Period::new(first, before(last)),
            Fault::LooksBackForEveryMeasure => {
                Period::new(Day::new(2024, 1, 1).expect("a real day"), last)
            }
            _ => return period,
        };
        let never = Day::new(1, 1, 1).expect("a real day");
        shorter.unwrap_or_else(|_| Period::new(never, never).expect("one day"))
    }

    /// An engine that holds only the facts that a card with this fault sees.
    async fn holding_less(&self, card: &Card) -> Result<MemoryAnalytics, AnalyticsError> {
        let labels = |fact: &Fact| {
            card.filters().iter().all(|filter| match &filter.value {
                Cell::Label(value) => fact.label(&filter.split) == Some(value),
                _ => true,
            })
        };
        let seen = |fact: &&Fact| match self.fault {
            Fault::CutsTheHistoryAtThePeriod => fact.within(card.period()),
            _ => labels(fact),
        };
        let facts: Vec<_> = self.seen().facts.values().filter(seen).cloned().collect();
        let fewer = MemoryAnalytics::default();
        fewer.take(&facts).await?;
        Ok(fewer)
    }

    fn answered(&self, card: &Card, got: Result<Table, CardRefused>) -> Result<Table, CardRefused> {
        match (self.fault, got) {
            (Fault::AnswersAnUnknownMeasure, Err(CardRefused::UnknownMeasure))
            | (Fault::AnswersAnUnfitFilter, Err(CardRefused::UnfitFilter))
            | (Fault::AnswersAnUnknownSplit, Err(CardRefused::UnknownSplit)) => Ok(empty()),
            (Fault::NamesAWrongUnit, Ok(table)) => Ok(without_unit(&table)),
            (Fault::AnswersNothing, Ok(table)) => Ok(rows_replaced(&table, Vec::new())),
            (Fault::AddsARowToNothing, Ok(table)) if table.rows().is_empty() => {
                let row = vec![Cell::Nothing; table.columns().len()];
                Ok(rows_replaced(&table, vec![row]))
            }
            (Fault::NamesTheNextDay, Ok(table)) => Ok(a_day_later(&table)),
            (Fault::RefusesEverySplit, _) if !card.splits().is_empty() => {
                Err(CardRefused::UnknownSplit)
            }
            (Fault::CountsOnlyTheRowsGiven, Ok(table)) => {
                Ok(rows_replaced(&table, table.rows().to_vec()))
            }
            (Fault::BreaksTiesBackwards, Ok(table)) if card.top().is_some() => {
                Ok(ties_backwards(&table, card.splits().len()))
            }
            (Fault::CutsAfterTheRowLimit, Ok(table)) => Ok(cut_late(card, table)),
            (_, got) => got,
        }
    }
}

fn after(day: Day) -> Day {
    Day::new(day.year(), day.month(), day.day() + 1)
        .or_else(|_| Day::new(day.year(), day.month() + 1, 1))
        .unwrap_or(day)
}

fn before(day: Day) -> Day {
    let ends = [31, 30, 29, 28].map(|end| Day::new(day.year(), day.month() - 1, end));
    Day::new(day.year(), day.month(), day.day() - 1)
        .ok()
        .or_else(|| ends.into_iter().find_map(Result::ok))
        .unwrap_or(day)
}

fn empty() -> Table {
    Table::new(Vec::new(), Vec::new()).expect("an empty table")
}

fn holds_a(filter: &Filter, kind: fn(&Cell) -> bool) -> bool {
    kind(&filter.value)
}

fn ties_backwards(table: &Table, value: usize) -> Table {
    let tied = |one: &Vec<Cell>, other: &Vec<Cell>| one.get(value) == other.get(value);
    let runs = table.rows().chunk_by(tied);
    let rows = runs.flat_map(|run| run.iter().rev().cloned()).collect();
    let turned = rows_replaced(table, rows).out_of(table.found());
    turned.expect("as many rows")
}

/// Cuts a whole table, which was already refused if it was too long.
fn cut_late(card: &Card, table: Table) -> Table {
    let Some(Top::Most(rows) | Top::Last(rows)) = card.top() else {
        return table;
    };
    let kept = table.rows().iter().take(rows.get()).cloned().collect();
    let cut = rows_replaced(&table, kept).out_of(table.found());
    cut.expect("fewer rows")
}

fn rows_replaced(table: &Table, rows: Vec<Vec<Cell>>) -> Table {
    Table::new(table.columns().to_vec(), rows).expect("a fair table")
}

fn without_unit(table: &Table) -> Table {
    let bare = |column: &Column| Column {
        unit: column.unit.map(|_| Unit::Unknown),
        ..column.clone()
    };
    let columns = table.columns().iter().map(bare).collect();
    Table::new(columns, table.rows().to_vec()).expect("a fair table")
}

fn a_day_later(table: &Table) -> Table {
    let later = |cell: &Cell| match cell {
        Cell::Day(day) => Cell::Day(after(*day)),
        other => other.clone(),
    };
    let rows = table.rows().iter();
    rows_replaced(
        table,
        rows.map(|row| row.iter().map(later).collect()).collect(),
    )
}

#[async_trait]
impl Analytics for Faulty {
    async fn take(&self, facts: &[Fact]) -> Result<(), AnalyticsError> {
        let taken: Vec<_> = facts.iter().filter_map(|fact| self.taken(fact)).collect();
        self.real.take(&taken).await
    }

    async fn forget(&self, scope: &Scope) -> Result<(), AnalyticsError> {
        let held: Vec<Key> = {
            let mut seen = self.seen();
            let held: Vec<Key> = seen.held.iter().copied().collect();
            if self.fault != Fault::ForgetsNothing {
                seen.held.retain(|(of, _)| of != scope);
            }
            let gone = held.iter().filter(|(of, _)| of == scope);
            seen.forgotten.extend(gone.copied());
            held
        };
        match self.fault {
            Fault::ForgetsNothing => Ok(()),
            Fault::ForgetsEveryone => {
                for (of, _) in held {
                    self.real.forget(&of).await?;
                }
                Ok(())
            }
            _ => self.real.forget(&self.scope(*scope)).await,
        }
    }

    fn catalogue(&self) -> Vec<Measure> {
        self.real.catalogue()
    }

    async fn ask(
        &self,
        scope: &Scope,
        cards: &[Card],
    ) -> Result<Vec<Result<Table, CardRefused>>, AnalyticsError> {
        let scope = self.scope(*scope);
        let asked: Vec<_> = cards
            .iter()
            .map(|card| self.asked(card, cards[0].period()))
            .collect();
        let most = match self.fault {
            Fault::AnswersAnyNumberOfCards => MOST_CARDS,
            _ => asked.len().max(1),
        };
        let mut got = Vec::new();
        let sees_less = matches!(
            self.fault,
            Fault::CutsTheHistoryAtThePeriod | Fault::HidesAnswersByTheFilters
        );
        for some in asked.chunks(if sees_less { 1 } else { most }) {
            got.extend(match some {
                [card] if sees_less => self.holding_less(card).await?.ask(&scope, some).await?,
                _ => self.real.ask(&scope, some).await?,
            });
        }
        let mut got: Vec<_> = cards
            .iter()
            .zip(got)
            .map(|(card, got)| self.answered(card, got))
            .collect();
        let refused = got.iter().find_map(|got| got.as_ref().err().copied());
        if let (Fault::RefusesAllTogether, Some(why)) = (self.fault, refused) {
            got = got.iter().map(|_| Err(why)).collect();
        }
        Ok(got)
    }
}
