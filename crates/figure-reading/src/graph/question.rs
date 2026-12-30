use super::Measured;
use crate::question::Question;

/// What a question about values asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphKind {
    /// The stretch in which one series fell although another rose.
    Against,
    /// The place where one series is above a second and below a third.
    Both,
    /// The place where two series are furthest apart.
    Furthest,
    /// The place where the usual order of two series is turned round.
    Turned,
}

/// What decides a question, by the names of the graph. `places` has an entry for
/// each option, in their order: one place, or the two ends of a stretch.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphProof {
    pub panel: String,
    pub series: Vec<String>,
    pub places: Vec<Vec<String>>,
    pub values: Vec<Deciding>,
}

/// One agreed value that an answer rests on.
#[derive(Clone, Debug, PartialEq)]
pub struct Deciding {
    pub series: String,
    pub place: String,
    pub value: Measured,
}

pub type GraphQuestion = Question<GraphKind, GraphProof>;
