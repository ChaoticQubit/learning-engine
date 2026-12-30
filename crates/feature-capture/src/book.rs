use align::BookText;
use contract::{BookId, PageIndex};
use gateway_store::StoreError;

use crate::halt::Halt;
use crate::held::Held;

/// The most pages of a book that are read, as the library takes them.
const MOST_PAGES: u32 = 5000;

/// The book of a video, made ready once for a job.
pub(crate) struct Book {
    pub(crate) index: BookText,
}

impl Book {
    pub(crate) async fn load(held: &Held<'_>, id: BookId) -> Result<Self, Halt> {
        let mut texts = Vec::new();
        for page in (0..MOST_PAGES).map(PageIndex::new) {
            match held.parts.books.page(&held.scope, id, page).await {
                Ok(page) => texts.push(page.text),
                Err(StoreError::NotFound) => break,
                Err(why) => return Err(why.into()),
            }
        }
        if texts.is_empty() {
            return Err(Halt::Gone);
        }
        let ready = tokio::task::spawn_blocking(|| Self {
            index: BookText::new(texts),
        });
        ready.await.map_err(Halt::failed)
    }
}
