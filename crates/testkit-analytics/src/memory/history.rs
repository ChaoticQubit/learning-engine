use std::collections::BTreeSet;
use std::iter::successors;

use contract::{Card, Cell, Column, Day, Label, Measure, Table, Unit};
use gateway_analytics::{CardRefused, Fact};

use super::{QUESTION, counts, keeps};
use crate::asking::label;

/// The answers that forgot a question which an earlier one knew, among all the
/// answers of one learner.
pub(super) fn lapses(mut facts: Vec<&Fact>) -> Vec<&Fact> {
    let result = label("result");
    facts.sort_by_key(|fact| (fact.at(), fact.id()));
    let mut known = BTreeSet::new();
    facts.retain(|fact| {
        let mut about = fact.about().iter();
        let question = about.find(|topic| topic.kind.as_str() == QUESTION);
        let Some(question) = question.map(|topic| topic.id) else {
            return false;
        };
        match fact.label(&result).map(Label::as_str) {
            Some("right") => {
                known.insert(question);
                false
            }
            Some("guess") | None => false,
            Some(_) => known.remove(&question),
        }
    });
    facts
}

/// The days up to the end of the period, one after the other, that hold a fact
/// which passes the filters, however long ago the run began.
pub(super) fn run(measure: &Measure, card: &Card, facts: &[&Fact]) -> Result<Table, CardRefused> {
    let last = card.period().last();
    let passing = facts.iter().filter(|fact| keeps(fact, card));
    let held: BTreeSet<Day> = passing.map(|fact| fact.day()).collect();
    let end = Some(last).filter(|day| held.contains(day));
    let from = end.or_else(|| last.previous());
    let run = successors(from, |day| day.previous()).take_while(|day| held.contains(day));
    let days = run.fold(0, |days, _| days + 1);
    let counted = facts.iter().any(|fact| counts(fact, card));
    let rows = (counted || days > 0).then(|| vec![Cell::Number(days)]);
    let value = Column {
        name: measure.id.clone(),
        unit: Some(Unit::Count),
    };
    let table = Table::new(vec![value], rows.into_iter().collect());
    table.map_err(|_| CardRefused::TooManyRows)
}
