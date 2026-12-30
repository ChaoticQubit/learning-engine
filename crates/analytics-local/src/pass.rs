use std::collections::BTreeMap;

use contract::{Card, Cell, Column, Label, MOST_SPLITS, Measure, Table, Unit};
use gateway_analytics::{CardRefused, Fact, measure_for};

use crate::measures::{self, Earlier, Measuring, Reach, Sum};
use crate::narrow::Narrow;
use crate::ranked::{self, Row};
use crate::splits::{By, Key, SPLITS};

/// One card while the facts go by.
struct Running<'card, 'facts> {
    card: &'card Card,
    measure: &'static dyn Measuring,
    splits: Vec<By>,
    filters: Vec<Narrow<'card>>,
    earlier: Earlier,
    rows: BTreeMap<[Key<'facts>; MOST_SPLITS], Sum>,
}

impl<'card, 'facts> Running<'card, 'facts> {
    fn start(catalogue: &[Measure], place: usize, card: &'card Card) -> Result<Self, CardRefused> {
        let listed = measure_for(catalogue, place, card)?;
        let measure = measures::named(&listed.id).ok_or(CardRefused::UnknownMeasure)?;
        let filters = card.filters().iter().map(Narrow::read);
        let filters = filters
            .collect::<Option<_>>()
            .ok_or(CardRefused::UnfitFilter)?;
        let by = |split: &Label| SPLITS.iter().find(|(name, ..)| *name == split.as_str());
        let splits = card
            .splits()
            .iter()
            .map(|split| {
                by(split)
                    .map(|&(_, by, _)| by)
                    .ok_or(CardRefused::UnknownSplit)
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            card,
            measure,
            splits,
            filters,
            earlier: Earlier::default(),
            rows: BTreeMap::new(),
        })
    }

    fn add(&mut self, fact: &'facts Fact) {
        let period = self.card.period();
        let inside = fact.within(period);
        let reach = self.measure.reach();
        if fact.day() > period.last() || (!inside && reach == Reach::Period) {
            return;
        }
        let keeps = |narrow: &Narrow| narrow.keeps(fact, period);
        let chooses = inside || reach == Reach::Filtered;
        let passes = chooses && self.filters.iter().all(keeps);
        let counted = inside && passes;
        if !passes && reach != Reach::Everything {
            return;
        }
        let Some(mark) = self.measure.mark(fact, &mut self.earlier) else {
            return;
        };
        if !counted && reach == Reach::Everything {
            return;
        }
        let mut row = [Key::Nothing; MOST_SPLITS];
        for (key, by) in row.iter_mut().zip(&self.splits) {
            let Some(found) = by.key(fact, self.card.period()) else {
                return;
            };
            *key = found;
        }
        let sum = self.rows.entry(row).or_default();
        if counted {
            sum.add(mark, fact.at());
        } else {
            sum.recall(mark);
        }
    }

    fn table(self) -> Result<Table, CardRefused> {
        let columns = self.columns();
        let width = self.splits.len();
        let period = self.card.period();
        let ranked = |(keys, sum): ([Key<'facts>; MOST_SPLITS], Sum)| {
            Row::new(keys, &sum, self.measure.finish(&sum, period))
        };
        let counted = |row: &Row| row.counted || row.numbers.first() != Some(&0);
        let rows = self.rows.into_iter().map(ranked);
        let mut rows: Vec<_> = rows.filter(counted).collect();
        let found = rows.len();
        if let Some(top) = self.card.top() {
            ranked::cut(&mut rows, top);
        }
        let cells = |row: Row| {
            let keys = row.keys.into_iter().take(width).map(Key::cell);
            keys.chain(row.numbers.into_iter().map(Cell::Number))
                .collect()
        };
        let rows = rows.into_iter().map(cells).collect();
        let table = Table::new(columns, rows).and_then(|table| table.out_of(found));
        table.map_err(|_| CardRefused::TooManyRows)
    }

    /// The splits, the measure, and the counts that stand beside it.
    fn columns(&self) -> Vec<Column> {
        let split = |name: &Label| Column::split(name.clone());
        let value = Column::value(self.card.measure().clone(), self.measure.unit());
        let count = |name: &&str| Some(Column::value(Label::new(*name).ok()?, Unit::Count));
        let beside = self.measure.beside().iter().filter_map(count);
        let splits = self.card.splits().iter().map(split);
        splits.chain([value]).chain(beside).collect()
    }
}

/// One table for each card, from one pass over the facts in the order they
/// happened.
pub(crate) fn answers<'facts>(
    cards: &[Card],
    facts: impl Iterator<Item = &'facts Fact>,
) -> Vec<Result<Table, CardRefused>> {
    let catalogue = measures::catalogue();
    let mut running: Vec<_> = cards
        .iter()
        .enumerate()
        .map(|(place, card)| Running::start(&catalogue, place, card))
        .collect();
    for fact in facts {
        for card in running.iter_mut().flatten() {
            card.add(fact);
        }
    }
    running
        .into_iter()
        .map(|card| card.and_then(Running::table))
        .collect()
}
