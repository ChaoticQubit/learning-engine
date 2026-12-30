use async_trait::async_trait;
use contract::{BookId, PageIndex, Scope};
use gateway_store::{Book, LibraryStore, NewJob, PageText, StoreError, StoredSection, Unfilled};

use crate::{Fault, Faulty};

#[async_trait]
impl LibraryStore for Faulty {
    async fn add_book(
        &self,
        scope: &Scope,
        book: &Book,
        pages: &[PageText],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        let announce = self.announced(announce);
        self.real
            .add_book(&self.scope(scope), book, pages, announce)
            .await
    }

    async fn books(&self, scope: &Scope) -> Result<Vec<Book>, StoreError> {
        assert!(self.fault != Fault::PanicOnBooks, "a broken store");
        let books = self.real.books(&self.scope(scope)).await?;
        Ok(self.listed(books))
    }

    async fn book(&self, scope: &Scope, id: BookId) -> Result<Option<Book>, StoreError> {
        self.real.book(&self.scope(scope), id).await
    }

    async fn page(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
    ) -> Result<PageText, StoreError> {
        self.real.page(&self.scope(scope), book, page).await
    }

    async fn labels(&self, scope: &Scope, book: BookId) -> Result<Vec<Option<String>>, StoreError> {
        self.real.labels(&self.scope(scope), book).await
    }

    async fn set_labels(
        &self,
        scope: &Scope,
        book: BookId,
        labels: &[Option<String>],
    ) -> Result<(), StoreError> {
        self.real.set_labels(&self.scope(scope), book, labels).await
    }

    async fn sections(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<StoredSection>, StoreError> {
        self.real.sections(&self.scope(scope), book).await
    }

    async fn set_sections(
        &self,
        scope: &Scope,
        book: BookId,
        sections: &[StoredSection],
    ) -> Result<(), StoreError> {
        self.real
            .set_sections(&self.scope(scope), book, sections)
            .await
    }

    async fn remove_book(&self, scope: &Scope, id: BookId) -> Result<(), StoreError> {
        self.real.remove_book(&self.scope(scope), id).await
    }

    async fn unfilled(&self) -> Result<Vec<Unfilled>, StoreError> {
        self.real.unfilled().await
    }
}
