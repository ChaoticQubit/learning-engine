use contract::{Label, PieceId, Topic};

/// What made a piece fit a search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Why {
    Words,
    Meaning,
    Both,
}

/// One found piece. `rank` is its place in the answer, the best being 1.
/// `kind` and `topics` are those of the piece, in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub id: PieceId,
    pub rank: u32,
    pub why: Why,
    pub kind: Label,
    pub topics: Vec<Topic>,
}
