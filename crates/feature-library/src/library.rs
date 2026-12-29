use std::sync::Arc;
use std::time::Duration;

use contract::{AddedBook, BookCard, BookId, Scope, Section, Timestamp};
use gateway_pdf::PdfReader;
use gateway_store::{Book, ContentHash, FileStore, LibraryStore, PlacedQuestion, StoreError};
use sha2::{Digest, Sha256};

use crate::read_book::{MOST_TEXT, READING_TIME, read_book};
use crate::{LibraryError, OpenBook, ReadBook, section_list};

const LONGEST_TITLE: usize = 300;

/// The books of each learner.
pub struct Library {
    pub(crate) books: Arc<dyn LibraryStore>,
    pub(crate) files: Arc<dyn FileStore>,
    pub(crate) reader: Arc<dyn PdfReader>,
    pub(crate) reading: Duration,
    most_text: usize,
}

impl Library {
    pub fn new(
        books: Arc<dyn LibraryStore>,
        files: Arc<dyn FileStore>,
        reader: Arc<dyn PdfReader>,
    ) -> Self {
        Self {
            books,
            files,
            reader,
            reading: READING_TIME,
            most_text: MOST_TEXT,
        }
    }

    /// The same library, which refuses a book that takes longer to read.
    pub fn reading_within(self, time: Duration) -> Self {
        Self {
            reading: time,
            ..self
        }
    }

    /// The same library, which refuses a book whose pages hold more bytes of
    /// text than this.
    pub fn taking_text_up_to(self, bytes: usize) -> Self {
        Self {
            most_text: bytes,
            ..self
        }
    }

    /// Takes seconds for a large file and blocks its thread, so the caller
    /// chooses which thread that is.
    pub fn read(&self, pdf: Arc<[u8]>) -> Result<ReadBook, LibraryError> {
        read_book(self.reader.as_ref(), pdf, self.reading, self.most_text)
    }

    /// Adding a file the learner already has gives that book and keeps its
    /// title. After a failure, adding again repairs it.
    pub async fn add(
        &self,
        scope: &Scope,
        now: Timestamp,
        title: &str,
        mut read: ReadBook,
    ) -> Result<AddedBook, LibraryError> {
        check_title(title)?;
        let labels = read.pages.labels.take();
        let sections = read.pages.sections.take();
        let pages = &read.pages;
        let (count, has_text, pages_unread) = (pages.texts.len(), pages.has_text, pages.unread);
        let book = match self.with_hash(scope, read.hash).await? {
            Some(old) => old,
            None => self.shelve(scope, now, title, read).await?,
        };
        if let Some(labels) = labels {
            self.books.set_labels(scope, book.id, &labels).await?;
        }
        if let Some(sections) = sections {
            self.books.set_sections(scope, book.id, &sections).await?;
        }
        Ok(AddedBook {
            book: card(book),
            pages: u32::try_from(count).map_err(|_| LibraryError::TooManyPages)?,
            has_text,
            pages_unread,
        })
    }

    pub async fn books(&self, scope: &Scope) -> Result<Vec<BookCard>, LibraryError> {
        let books = self.books.books(scope).await?;
        Ok(books.into_iter().map(card).collect())
    }

    /// The number printed on each page, in page order.
    pub async fn labels(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<Option<String>>, LibraryError> {
        Ok(self.books.labels(scope, book).await?)
    }

    /// The sections of the book with the counts that `questions` give them.
    pub async fn sections(
        &self,
        scope: &Scope,
        book: BookId,
        questions: &[PlacedQuestion],
        now: Timestamp,
    ) -> Result<Vec<Section>, LibraryError> {
        let kept = self.books.sections(scope, book).await?;
        Ok(section_list(kept, questions, now))
    }

    /// Opens the file on the thread that polls this, and blocks it meanwhile.
    pub async fn open(&self, scope: &Scope, book: BookId) -> Result<OpenBook, LibraryError> {
        let book = self.books.book(scope, book).await?;
        let book = book.ok_or(StoreError::NotFound)?;
        let pdf = self.files.file(scope, &book.hash).await?;
        Ok(OpenBook::new(self.reader.open(pdf)?))
    }

    async fn with_hash(
        &self,
        scope: &Scope,
        hash: ContentHash,
    ) -> Result<Option<Book>, StoreError> {
        let books = self.books.books(scope).await?;
        Ok(books.into_iter().find(|book| book.hash == hash))
    }

    /// Saves the file first, so no book is ever without its file.
    async fn shelve(
        &self,
        scope: &Scope,
        now: Timestamp,
        title: &str,
        read: ReadBook,
    ) -> Result<Book, StoreError> {
        let book = Book {
            id: book_id(scope, read.hash),
            title: title.to_owned(),
            hash: read.hash,
            added: now,
        };
        self.files.put_file(scope, &book.hash, read.pdf).await?;
        match self
            .books
            .add_book(scope, &book, &read.pages.texts, &[])
            .await
        {
            Ok(()) => Ok(book),
            Err(StoreError::Duplicate) => {
                let first = self.with_hash(scope, book.hash).await?;
                first.ok_or(StoreError::Duplicate)
            }
            Err(why) => Err(why),
        }
    }
}

fn check_title(title: &str) -> Result<(), LibraryError> {
    if title.trim().is_empty() {
        return Err(LibraryError::BlankTitle);
    }
    if title.chars().count() > LONGEST_TITLE {
        return Err(LibraryError::TitleTooLong);
    }
    Ok(())
}

/// One id for each file of each learner, since ids are unique for everyone.
fn book_id(scope: &Scope, hash: ContentHash) -> BookId {
    let digest = Sha256::new()
        .chain_update(scope.tenant.uuid().as_bytes())
        .chain_update(scope.learner.uuid().as_bytes())
        .chain_update(hash.as_bytes())
        .finalize();
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&digest[..16]);
    BookId::from_bytes(bytes)
}

fn card(book: Book) -> BookCard {
    BookCard {
        id: book.id,
        title: book.title,
        added: book.added,
    }
}
