use std::sync::Arc;

use contract::{
    AddedBook, BookCard, BookId, BookView, CharRange, Code, LongestSide, PageIndex, PageSize,
    PageView, Quote, Scope, Section,
};
use feature_library::{Library, LibraryError, OpenBook, quote};
use gateway_pdf::{PdfError, PdfReader};
use gateway_store::{Store, StudyStore};
use tokio::runtime::Handle;

use crate::png::png;
use crate::shelf::Shelf;
use crate::{Clock, EngineError};

/// The books of each learner and their pages.
#[derive(Clone)]
pub struct Books {
    library: Arc<Library>,
    shelf: Arc<Shelf>,
    study: Arc<dyn StudyStore>,
    clock: Arc<dyn Clock>,
}

impl Books {
    pub(crate) fn new(
        store: Arc<dyn Store>,
        pdf: Arc<dyn PdfReader>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            library: Arc::new(Library::new(store.clone(), store.clone(), pdf)),
            study: store,
            shelf: Arc::default(),
            clock,
        }
    }

    pub async fn add(
        &self,
        scope: &Scope,
        title: String,
        pdf: Arc<[u8]>,
    ) -> Result<AddedBook, EngineError> {
        let (books, scope) = (self.clone(), *scope);
        let runtime = Handle::current();
        blocking(move || {
            let read = books.library.read(pdf)?;
            let now = books.clock.now();
            let adding = books.library.add(&scope, now, &title, read);
            Ok(runtime.block_on(adding)?)
        })
        .await
    }

    pub async fn list(&self, scope: &Scope) -> Result<Vec<BookCard>, EngineError> {
        Ok(self.library.books(scope).await?)
    }

    pub async fn view(&self, scope: &Scope, book: BookId) -> Result<BookView, EngineError> {
        let pages = self.open(scope, book).await?.page_count();
        let cards = self.list(scope).await?;
        let found = cards.into_iter().find(|card| card.id == book);
        let gone = || EngineError::new(Code::NotFound, "not found");
        Ok(BookView {
            book: found.ok_or_else(gone)?,
            pages,
        })
    }

    /// The number printed on each page, in page order.
    pub async fn labels(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<Option<String>>, EngineError> {
        Ok(self.library.labels(scope, book).await?)
    }

    pub(crate) fn library(&self) -> Arc<Library> {
        self.library.clone()
    }

    /// The sections of the book in reading order, each with the number of its
    /// questions and of those that are due.
    pub async fn sections(&self, scope: &Scope, book: BookId) -> Result<Vec<Section>, EngineError> {
        let questions = self.study.question_places(scope, book).await?;
        let now = self.clock.now();
        Ok(self.library.sections(scope, book, &questions, now).await?)
    }

    /// Looks for the labels and sections of the books that were added before
    /// they were kept, and says which could not be done.
    pub async fn fill_old_books(&self) -> Result<Vec<(BookId, String)>, EngineError> {
        let library = self.library.clone();
        let runtime = Handle::current();
        let reading = blocking(move || Ok(runtime.block_on(library.fill_old_books())?));
        let failed = reading.await?.into_iter();
        Ok(failed.map(|(book, why)| (book, why.to_string())).collect())
    }

    /// The size of every page, in page order.
    pub async fn sizes(&self, scope: &Scope, book: BookId) -> Result<Vec<PageSize>, EngineError> {
        self.on_open(scope, book, OpenBook::sizes).await
    }

    pub async fn page(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
    ) -> Result<PageView, EngineError> {
        self.on_open(scope, book, move |open| open.page(page)).await
    }

    /// The page as a PNG whose longest side has `side` pixels.
    pub async fn picture(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
        side: u32,
    ) -> Result<Vec<u8>, EngineError> {
        let side = LongestSide::new(side)
            .map_err(|why| EngineError::new(Code::Refused, why.to_string()))?;
        let drawn = self.on_open(scope, book, move |open| open.picture(page, side));
        let picture = drawn.await?;
        blocking(move || png(&picture)).await
    }

    pub async fn quote(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
        range: CharRange,
    ) -> Result<Quote, EngineError> {
        let view = self.page(scope, book, page).await?;
        Ok(quote(page, &view, range)?)
    }

    /// Runs `job` on the open book. A book whose document is lost gives
    /// nothing more, so it is forgotten and the next request opens it again.
    async fn on_open<T: Send + 'static>(
        &self,
        scope: &Scope,
        book: BookId,
        job: impl FnOnce(&OpenBook) -> Result<T, LibraryError> + Send + 'static,
    ) -> Result<T, EngineError> {
        let open = self.open(scope, book).await?;
        let done = blocking(move || Ok(job(&open))).await?;
        if matches!(done, Err(LibraryError::Pdf(PdfError::Lost))) {
            self.shelf.forget((*scope, book));
        }
        Ok(done?)
    }

    async fn open(&self, scope: &Scope, book: BookId) -> Result<OpenBook, EngineError> {
        let (library, scope) = (self.library.clone(), *scope);
        let runtime = Handle::current();
        let opening = blocking(move || Ok(runtime.block_on(library.open(&scope, book))?));
        self.shelf.get((scope, book), opening).await
    }
}

/// Runs `job` on a thread where it holds up nobody else.
async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, EngineError> + Send + 'static,
) -> Result<T, EngineError> {
    let done = tokio::task::spawn_blocking(job).await;
    done.unwrap_or_else(|_| Err(EngineError::internal()))
}

impl From<LibraryError> for EngineError {
    fn from(why: LibraryError) -> Self {
        let code = match &why {
            LibraryError::Store(why) => return why.into(),
            LibraryError::Pdf(why) => return why.into(),
            LibraryError::FileTooLarge => Code::TooLarge,
            LibraryError::SectionGone => Code::OutOfDate,
            LibraryError::NoPages => Code::BadFile,
            LibraryError::BlankTitle
            | LibraryError::TitleTooLong
            | LibraryError::TooManyPages
            | LibraryError::TooMuchText
            | LibraryError::TooSlow
            | LibraryError::NoWords
            | LibraryError::PassageTooLong(_)
            | LibraryError::TooMuchChosen => Code::Refused,
            _ => return Self::internal(),
        };
        Self::new(code, why.to_string())
    }
}
