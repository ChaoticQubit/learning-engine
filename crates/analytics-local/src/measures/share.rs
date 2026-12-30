use contract::names::result::RIGHT;
use contract::{Period, Shape, Unit};
use gateway_analytics::Fact;

use super::{Earlier, Mark, Measuring, Sum};
use crate::words::result;

/// The share of answers with the result right.
pub(crate) struct Share;

impl Measuring for Share {
    fn id(&self) -> &'static str {
        "share"
    }

    fn unit(&self) -> Unit {
        Unit::Share
    }

    fn shapes(&self) -> &'static [Shape] {
        &[Shape::Figure, Shape::Bars, Shape::Line]
    }

    fn beside(&self) -> &'static [&'static str] {
        &["right", "answers"]
    }

    fn mark(&self, fact: &Fact, _: &mut Earlier) -> Option<Mark> {
        result(fact).map(|given| Mark::of((given == RIGHT).into()))
    }

    fn finish(&self, sum: &Sum, _: Period) -> Vec<i64> {
        vec![sum.mean(10_000), sum.total, sum.count]
    }
}
