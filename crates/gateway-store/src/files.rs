use std::sync::Arc;

use async_trait::async_trait;
use contract::Scope;

use crate::{ContentHash, StoreError};

/// The files of each learner, each under the hash of its content. A learner
/// never sees the file of another, and two may keep the same hash.
#[async_trait]
pub trait FileStore: Send + Sync {
    /// The same hash again changes nothing. The store does not check that the
    /// bytes match the hash: the caller made the hash.
    async fn put_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        bytes: Arc<[u8]>,
    ) -> Result<(), StoreError>;

    /// `NotFound` for a file the learner does not have, also when another
    /// learner has it.
    async fn file(&self, scope: &Scope, hash: &ContentHash) -> Result<Arc<[u8]>, StoreError>;
}
