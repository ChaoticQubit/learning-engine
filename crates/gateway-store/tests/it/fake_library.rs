use async_trait::async_trait;
use contract::{BookId, PageIndex, Scope};
use gateway_store::{Book, LibraryStore, NewJob, PageText, StoreError, StoredSection, Unfilled};

use crate::Fake;

#[async_trait]
impl LibraryStore for Fake {
    async fn add_book(
        &self,
        _: &Scope,
        _: &Book,
        _: &[PageText],
        _: &[NewJob],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn books(&self, _: &Scope) -> Result<Vec<Book>, StoreError> {
        Ok(Vec::new())
    }

    async fn book(&self, _: &Scope, _: BookId) -> Result<Option<Book>, StoreError> {
        Ok(None)
    }

    async fn page(&self, _: &Scope, _: BookId, _: PageIndex) -> Result<PageText, StoreError> {
        Err(StoreError::NotFound)
    }

    async fn labels(&self, _: &Scope, _: BookId) -> Result<Vec<Option<String>>, StoreError> {
        Err(StoreError::NotFound)
    }

    async fn set_labels(
        &self,
        _: &Scope,
        _: BookId,
        _: &[Option<String>],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn sections(&self, _: &Scope, _: BookId) -> Result<Vec<StoredSection>, StoreError> {
        Err(StoreError::NotFound)
    }

    async fn set_sections(
        &self,
        _: &Scope,
        _: BookId,
        _: &[StoredSection],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn remove_book(&self, _: &Scope, _: BookId) -> Result<(), StoreError> {
        Ok(())
    }

    async fn unfilled(&self) -> Result<Vec<Unfilled>, StoreError> {
        Ok(Vec::new())
    }
}
