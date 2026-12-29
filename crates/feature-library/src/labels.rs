use std::time::Instant;

use contract::{BookId, Scope};
use gateway_pdf::PdfError;
use gateway_store::StoreError;

use crate::read_book::labels_of;
use crate::{Library, LibraryError};

impl Library {
    /// Looks for the labels of the books that were added before they were
    /// kept, and says which could not be done. Each book is kept on its own, so
    /// a stop in the middle leaves the others for the next time. It blocks its
    /// thread like [`Library::read`].
    pub async fn label_old_books(&self) -> Result<Vec<(BookId, LibraryError)>, LibraryError> {
        let mut failed = Vec::new();
        for waiting in self.books.unfilled().await? {
            if !waiting.labels {
                continue;
            }
            if let Err(why) = self.label_book(&waiting.scope, waiting.book).await {
                failed.push((waiting.book, why));
            }
        }
        Ok(failed)
    }

    async fn label_book(&self, scope: &Scope, id: BookId) -> Result<(), LibraryError> {
        let book = self.books.book(scope, id).await?;
        let book = book.ok_or(StoreError::NotFound)?;
        let pdf = self.files.file(scope, &book.hash).await?;
        let end = Instant::now() + self.reading;
        let labels = labels_of(self.reader.as_ref(), &pdf, end)?;
        let labels = labels.ok_or(PdfError::Lost)?;
        Ok(self.books.set_labels(scope, id, &labels).await?)
    }
}
