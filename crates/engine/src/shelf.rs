use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contract::{BookId, Scope};
use feature_library::OpenBook;
use tokio::sync::OnceCell;

use crate::EngineError;

const MOST_OPEN: usize = 2;

/// Whose book it is comes first, so a learner never finds another's.
type Key = (Scope, BookId);
type Slot = Arc<OnceCell<OpenBook>>;

/// The books that are kept open, the one used last at the end.
#[derive(Default)]
pub(crate) struct Shelf {
    slots: Mutex<Vec<(Key, Slot)>>,
}

impl Shelf {
    /// The open book of `key`, opened by `opening` when it is not kept. Calls
    /// that meet here share one opening, and nobody waits for another book.
    pub(crate) async fn get(
        &self,
        key: Key,
        opening: impl Future<Output = Result<OpenBook, EngineError>>,
    ) -> Result<OpenBook, EngineError> {
        let slot = self.slot(key);
        let found = slot.get_or_try_init(|| opening).await.cloned();
        drop(slot);
        self.tidy();
        found
    }

    pub(crate) fn forget(&self, key: Key) {
        self.lock().retain(|(other, _)| *other != key);
    }

    fn slot(&self, key: Key) -> Slot {
        let mut slots = self.lock();
        let kept = slots.iter().position(|(other, _)| *other == key);
        let slot = kept.map_or_else(Slot::default, |at| slots.remove(at).1);
        slots.push((key, slot.clone()));
        slot
    }

    /// Drops what holds no book and nobody waits for, also when the one who
    /// asked gave up, then the books used longest ago.
    fn tidy(&self) {
        let mut slots = self.lock();
        slots.retain(|(_, slot)| slot.initialized() || Arc::strong_count(slot) > 1);
        let open = slots.iter().filter(|(_, slot)| slot.initialized()).count();
        let mut too_many = open.saturating_sub(MOST_OPEN);
        slots.retain(|(_, slot)| {
            let goes = too_many > 0 && slot.initialized();
            too_many -= usize::from(goes);
            !goes
        });
    }

    fn lock(&self) -> MutexGuard<'_, Vec<(Key, Slot)>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
