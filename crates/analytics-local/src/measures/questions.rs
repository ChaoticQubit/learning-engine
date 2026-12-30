use contract::{Shape, Unit};
use gateway_analytics::Fact;

use super::{Earlier, Mark, Measuring};
use crate::words::answered;

/// How many questions were answered.
pub(crate) struct Questions;

impl Measuring for Questions {
    fn id(&self) -> &'static str {
        "questions"
    }

    fn unit(&self) -> Unit {
        Unit::Count
    }

    fn shapes(&self) -> &'static [Shape] {
        &[Shape::Figure, Shape::Bars, Shape::Line, Shape::Ring]
    }

    fn mark(&self, fact: &Fact, _: &mut Earlier) -> Option<Mark> {
        answered(fact).then(|| Mark::of(1))
    }
}
