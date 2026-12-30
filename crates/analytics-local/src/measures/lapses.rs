use contract::names::result::{GUESS, RIGHT};
use contract::names::topic::QUESTION;
use contract::{Shape, Unit};
use gateway_analytics::Fact;

use super::{Earlier, Mark, Measuring, Reach};
use crate::words::result;

/// How often a question that was right is then partly, wrong or not known. A
/// guess says neither that it is known nor that it is forgotten. What made it
/// known may lie before the period or outside the filters.
pub(crate) struct Lapses;

impl Measuring for Lapses {
    fn id(&self) -> &'static str {
        "lapses"
    }

    fn unit(&self) -> Unit {
        Unit::Count
    }

    fn shapes(&self) -> &'static [Shape] {
        &[Shape::Figure, Shape::Bars, Shape::Table]
    }

    fn reach(&self) -> Reach {
        Reach::Everything
    }

    fn mark(&self, fact: &Fact, earlier: &mut Earlier) -> Option<Mark> {
        let given = result(fact)?;
        let mut about = fact.about().iter().rev();
        let question = about.find(|topic| topic.kind.as_str() == QUESTION)?.id;
        match given {
            RIGHT => {
                earlier.known.insert(question);
                None
            }
            GUESS => None,
            _ => earlier.known.remove(&question).then(|| Mark::of(1)),
        }
    }
}
