use contract::Scope;
use gateway_search::{Batch, Hit, Piece, Query, SearchIndex, Sought};
pub use testkit_shared::mine as me;
pub(crate) use testkit_shared::{id, label, scope, topic};

pub(crate) const NONE: [u128; 0] = [];

pub fn piece(number: u128, text: &str) -> Piece {
    Piece {
        id: id(number),
        kind: label("note"),
        topics: Vec::new(),
        language: None,
        text: text.to_owned(),
    }
}

pub async fn put(index: &dyn SearchIndex, scope: &Scope, pieces: Vec<Piece>) {
    let batch = Batch::new(pieces).expect("within the limits");
    index.put(scope, &batch).await.expect("puts");
}

pub(crate) fn sought(text: &str) -> Sought {
    Sought {
        text: text.to_owned(),
        kinds: Vec::new(),
        topics: Vec::new(),
        most: 10,
    }
}

pub(crate) async fn hits(index: &dyn SearchIndex, scope: &Scope, sought: Sought) -> Vec<Hit> {
    let query = Query::new(sought).expect("within the limits");
    index.find(scope, &query).await.expect("finds")
}

/// The numbers of the pieces found, the best first.
pub(crate) async fn found(index: &dyn SearchIndex, scope: &Scope, sought: Sought) -> Vec<u128> {
    let hits = hits(index, scope, sought).await;
    hits.iter().map(|hit| hit.id.uuid().as_u128()).collect()
}

/// The numbers of the pieces that fit the text, smallest first.
pub async fn matching(index: &dyn SearchIndex, scope: &Scope, text: &str) -> Vec<u128> {
    let mut numbers = found(index, scope, sought(text)).await;
    numbers.sort_unstable();
    numbers
}
