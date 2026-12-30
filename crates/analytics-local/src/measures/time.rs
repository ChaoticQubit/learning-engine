use contract::{Shape, Unit};
use gateway_analytics::Fact;

use super::{Earlier, Mark, Measuring};
use crate::words::practised;

/// The time practised.
pub(crate) struct Time;

impl Measuring for Time {
    fn id(&self) -> &'static str {
        "time"
    }

    fn unit(&self) -> Unit {
        Unit::Milliseconds
    }

    fn shapes(&self) -> &'static [Shape] {
        &[
            Shape::Figure,
            Shape::Bars,
            Shape::Line,
            Shape::HeatMap,
            Shape::Table,
        ]
    }

    fn mark(&self, fact: &Fact, _: &mut Earlier) -> Option<Mark> {
        practised(fact).map(Mark::of)
    }
}
