use std::iter::successors;

use contract::{Day, Period, Shape, Unit};
use gateway_analytics::Fact;

use super::{Earlier, Mark, Measuring, Reach, Sum};
use crate::words::answered;

/// The learner's days with an answer, one after the other, up to the last day
/// of the period or the day before it, however long ago the run began.
pub(crate) struct DaysInARow;

impl Measuring for DaysInARow {
    fn id(&self) -> &'static str {
        "days-in-a-row"
    }

    fn unit(&self) -> Unit {
        Unit::Count
    }

    fn shapes(&self) -> &'static [Shape] {
        &[Shape::Figure]
    }

    fn splittable(&self) -> bool {
        false
    }

    fn reach(&self) -> Reach {
        Reach::Filtered
    }

    fn mark(&self, fact: &Fact, _: &mut Earlier) -> Option<Mark> {
        answered(fact).then(|| Mark {
            amount: 0,
            day: Some(fact.day()),
        })
    }

    fn finish(&self, sum: &Sum, period: Period) -> Vec<i64> {
        let held = |day: &Day| sum.days.contains(day);
        let last = Some(period.last()).filter(held);
        let from = last.or_else(|| period.last().previous());
        let run = successors(from, |day| day.previous()).take_while(held);
        vec![run.fold(0, |days, _| days + 1)]
    }
}
