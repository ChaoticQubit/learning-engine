use async_trait::async_trait;
use contract::{PieceId, Scope, Topic};

use crate::{Batch, Filled, Hit, Query, SearchError, Source};

/// Finds again the pieces of each learner. It holds only copies, so it can be
/// thrown away and filled again. Every call stays inside its `Scope`, and a
/// write is kept whole or not at all.
#[async_trait]
pub trait SearchIndex: Send + Sync {
    /// A piece takes the place of the one with the same id. Of an id twice in a
    /// batch the last one stays.
    async fn put(&self, scope: &Scope, batch: &Batch) -> Result<(), SearchError>;

    /// An unknown id changes nothing.
    async fn remove(&self, scope: &Scope, id: PieceId) -> Result<(), SearchError>;

    /// Removes the pieces of the source and its note.
    async fn remove_source(&self, scope: &Scope, source: &Source) -> Result<(), SearchError>;

    /// Removes every piece that is about the topic, and the notes of the
    /// sources about it.
    async fn remove_topic(&self, scope: &Scope, topic: &Topic) -> Result<(), SearchError>;

    /// Removes every piece and note of the learner.
    async fn forget(&self, scope: &Scope) -> Result<(), SearchError>;

    /// Notes that all pieces of the source are in, in place of an older note.
    async fn note_filled(&self, scope: &Scope, filled: &Filled) -> Result<(), SearchError>;

    /// The notes of the learner, in no order. An index that was emptied has
    /// none.
    async fn filled(&self, scope: &Scope) -> Result<Vec<Filled>, SearchError>;

    /// The best hits first, the same for the same content. Capital letters and
    /// accents do not matter, and no text is a command. An engine may weigh
    /// rare words more; of two pieces alike in length, one with the searched
    /// words of the other and more ranks higher. A text without a word finds
    /// nothing.
    async fn find(&self, scope: &Scope, query: &Query) -> Result<Vec<Hit>, SearchError>;
}
