use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use contract::{
    AnswerId, BookId, CaptureId, HighlightId, JobId, Memory, QuestionId, Scope, VideoPage,
};
use gateway_store::{Answer, ContentHash, Question, StoreError, Video};

use super::jobs::Held;
use super::library::Shelved;
use super::marks::HeldMark;

/// A database that lives in memory, for tests of features and of the engine.
/// One lock around all its data makes each call one step.
#[derive(Debug, Default)]
pub struct MemoryStore {
    state: Mutex<State>,
}

/// Every record by its id, next to the learner who owns it.
pub(super) type Records<K, V> = BTreeMap<K, (Scope, V)>;

#[derive(Clone, Debug, Default)]
pub(super) struct State {
    pub(super) books: Records<BookId, Shelved>,
    pub(super) videos: Records<CaptureId, Video>,
    pub(super) video_pages: BTreeMap<(CaptureId, u32), VideoPage>,
    pub(super) marks: Records<HighlightId, HeldMark>,
    pub(super) questions: Records<QuestionId, Question>,
    pub(super) answers: Records<AnswerId, Answer>,
    pub(super) memories: BTreeMap<QuestionId, Memory>,
    pub(super) jobs: Records<JobId, Held>,
    pub(super) files: BTreeMap<(Scope, ContentHash), Arc<[u8]>>,
}

impl MemoryStore {
    /// Runs one call on a copy of the data, and keeps the copy only when the
    /// call succeeds.
    pub(super) fn step<T>(
        &self,
        call: impl FnOnce(&mut State) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| StoreError::Unavailable("an earlier call panicked".to_owned()))?;
        let mut draft = state.clone();
        let done = call(&mut draft)?;
        *state = draft;
        Ok(done)
    }
}

/// The record the learner has under `id`.
pub(super) fn find<'a, K: Ord, V>(
    records: &'a Records<K, V>,
    scope: &Scope,
    id: &K,
) -> Option<&'a V> {
    records
        .get(id)
        .and_then(|(owner, record)| (owner == scope).then_some(record))
}

/// Whether the learner already saved this under `id`. `Duplicate` when the id
/// holds something else or belongs to another learner.
pub(super) fn known<K: Ord, V>(
    records: &Records<K, V>,
    scope: &Scope,
    id: &K,
    same: impl FnOnce(&V) -> bool,
) -> Result<bool, StoreError> {
    match records.get(id) {
        None => Ok(false),
        Some((owner, record)) if owner == scope && same(record) => Ok(true),
        Some(_) => Err(StoreError::Duplicate),
    }
}

/// The learner's records, in no promised order.
pub(super) fn owned<'a, K, V>(
    records: &'a Records<K, V>,
    scope: &'a Scope,
) -> impl Iterator<Item = &'a V> {
    records
        .values()
        .filter_map(move |(owner, record)| (owner == scope).then_some(record))
}
