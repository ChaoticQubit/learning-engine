use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use contract::{BookId, PageIndex, Scope};
use gateway_store::{
    Book, ContentHash, FileStore, LibraryStore, NewJob, PageText, StoreError, StoredSection,
    Unfilled,
};

use super::MemoryStore;
use super::jobs::add_jobs;
use super::removal;
use super::store::{State, find, known, owned};

/// A book and its pages, which together are its content, and its labels
/// once somebody has looked for them.
#[derive(Clone, Debug)]
pub(super) struct Shelved {
    book: Book,
    pages: BTreeMap<PageIndex, String>,
    labels: Option<Vec<Option<String>>>,
    sections: Option<Vec<StoredSection>>,
}

impl Shelved {
    /// What tells the file of the book from others.
    pub(super) fn hash(&self) -> ContentHash {
        self.book.hash
    }
}

impl MemoryStore {
    /// Writes what was found in the file of a book of the learner.
    fn keep(
        &self,
        scope: &Scope,
        book: BookId,
        write: impl FnOnce(&mut Shelved),
    ) -> Result<(), StoreError> {
        self.step(|state| {
            let held = find(&state.books, scope, &book).cloned();
            let mut shelved = held.ok_or(StoreError::NotFound)?;
            write(&mut shelved);
            state.books.insert(book, (*scope, shelved));
            Ok(())
        })
    }
}

#[async_trait]
impl LibraryStore for MemoryStore {
    async fn add_book(
        &self,
        scope: &Scope,
        book: &Book,
        pages: &[PageText],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(|state| add_book(state, scope, book, pages, announce))
    }

    async fn books(&self, scope: &Scope) -> Result<Vec<Book>, StoreError> {
        self.step(|state| {
            let mut books: Vec<Book> = owned(&state.books, scope)
                .map(|shelved| shelved.book.clone())
                .collect();
            books.sort_by_key(|book| (book.added, book.id));
            Ok(books)
        })
    }

    async fn book(&self, scope: &Scope, id: BookId) -> Result<Option<Book>, StoreError> {
        self.step(|state| Ok(find(&state.books, scope, &id).map(|shelved| shelved.book.clone())))
    }

    async fn page(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
    ) -> Result<PageText, StoreError> {
        self.step(|state| {
            let text = find(&state.books, scope, &book)
                .and_then(|shelved| shelved.pages.get(&page))
                .ok_or(StoreError::NotFound)?;
            Ok(PageText {
                page,
                text: text.clone(),
            })
        })
    }

    async fn labels(&self, scope: &Scope, book: BookId) -> Result<Vec<Option<String>>, StoreError> {
        self.step(|state| {
            let shelved = find(&state.books, scope, &book).ok_or(StoreError::NotFound)?;
            let none = || vec![None; shelved.pages.len()];
            Ok(shelved.labels.clone().unwrap_or_else(none))
        })
    }

    async fn set_labels(
        &self,
        scope: &Scope,
        book: BookId,
        labels: &[Option<String>],
    ) -> Result<(), StoreError> {
        self.keep(scope, book, |shelved| {
            shelved.labels = Some(labels.to_vec());
        })
    }

    async fn sections(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<StoredSection>, StoreError> {
        self.step(|state| {
            let shelved = find(&state.books, scope, &book).ok_or(StoreError::NotFound)?;
            Ok(shelved.sections.clone().unwrap_or_default())
        })
    }

    async fn set_sections(
        &self,
        scope: &Scope,
        book: BookId,
        sections: &[StoredSection],
    ) -> Result<(), StoreError> {
        self.keep(scope, book, |shelved| {
            shelved.sections = Some(sections.to_vec());
        })
    }

    async fn remove_book(&self, scope: &Scope, id: BookId) -> Result<(), StoreError> {
        self.step(|state| removal::book(state, scope, id))
    }

    async fn unfilled(&self) -> Result<Vec<Unfilled>, StoreError> {
        self.step(|state| {
            let books = state.books.values();
            let waiting = books.map(|(scope, shelved)| Unfilled {
                scope: *scope,
                book: shelved.book.id,
                labels: shelved.labels.is_none(),
                sections: shelved.sections.is_none(),
            });
            Ok(waiting
                .filter(|waiting| waiting.labels || waiting.sections)
                .collect())
        })
    }
}

#[async_trait]
impl FileStore for MemoryStore {
    async fn put_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        bytes: Arc<[u8]>,
    ) -> Result<(), StoreError> {
        self.step(|state| {
            state.files.entry((*scope, *hash)).or_insert(bytes);
            Ok(())
        })
    }

    async fn file(&self, scope: &Scope, hash: &ContentHash) -> Result<Arc<[u8]>, StoreError> {
        self.step(|state| {
            let kept = state.files.get(&(*scope, *hash));
            kept.cloned().ok_or(StoreError::NotFound)
        })
    }
}

fn add_book(
    state: &mut State,
    scope: &Scope,
    book: &Book,
    pages: &[PageText],
    announce: &[NewJob],
) -> Result<(), StoreError> {
    let shelved = Shelved {
        book: book.clone(),
        pages: by_index(pages)?,
        labels: None,
        sections: None,
    };
    let same = |old: &Shelved| old.book == shelved.book && old.pages == shelved.pages;
    if known(&state.books, scope, &book.id, same)? {
        return Ok(());
    }
    if owned(&state.books, scope).any(|old| old.book.hash == book.hash) {
        return Err(StoreError::Duplicate);
    }
    state.books.insert(book.id, (*scope, shelved));
    add_jobs(state, scope, announce).map(drop)
}

fn by_index(pages: &[PageText]) -> Result<BTreeMap<PageIndex, String>, StoreError> {
    let mut indexed = BTreeMap::new();
    for page in pages {
        let earlier = indexed.insert(page.page, page.text.clone());
        if earlier.is_some_and(|text| text != page.text) {
            return Err(StoreError::Duplicate);
        }
    }
    Ok(indexed)
}
