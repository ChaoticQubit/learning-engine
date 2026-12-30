use contract::{Period, Shape, Unit};
use gateway_analytics::Fact;

use super::{Earlier, Mark, Measuring, Sum};
use crate::words::{active, answered};

/// The mean time for a question.
pub(crate) struct Pace;

impl Measuring for Pace {
    fn id(&self) -> &'static str {
        "pace"
    }

    fn unit(&self) -> Unit {
        Unit::Milliseconds
    }

    fn shapes(&self) -> &'static [Shape] {
        &[Shape::Figure, Shape::Bars, Shape::Table]
    }

    fn beside(&self) -> &'static [&'static str] {
        &["answers"]
    }

    fn mark(&self, fact: &Fact, _: &mut Earlier) -> Option<Mark> {
        active(fact).filter(|_| answered(fact)).map(Mark::of)
    }

    fn finish(&self, sum: &Sum, _: Period) -> Vec<i64> {
        vec![sum.mean(1), sum.count]
    }
}
