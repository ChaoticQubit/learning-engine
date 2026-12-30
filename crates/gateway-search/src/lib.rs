mod error;
mod hit;
mod index;
mod piece;
mod query;
mod source;
mod words;

pub use error::SearchError;
pub use hit::{Hit, Why};
pub use index::SearchIndex;
pub use piece::{Batch, MOST_PIECES, MOST_TEXT, MOST_TOPICS, Piece};
pub use query::{MOST_HITS, MOST_KINDS, MOST_QUERY, Query, Sought};
pub use source::{Filled, Source};
pub use words::{spaced, words};
