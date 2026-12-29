use std::time::Instant;

use contract::{BookId, Scope};
use gateway_pdf::PdfError;
use gateway_store::{StoreError, Unfilled};

use crate::read_book::Reading;
use crate::{Library, LibraryError};

impl Library {
    /// Looks at the books that were added before all that is looked for now was
    /// kept, and says which could not be done. Each book and each thing is
    /// kept on its own, so a stop leaves the rest for the next time. It blocks
    /// its thread like [`Library::read`].
    pub async fn fill_old_books(&self) -> Result<Vec<(BookId, LibraryError)>, LibraryError> {
        let mut failed = Vec::new();
        for waiting in self.books.unfilled().await? {
            if let Err(why) = self.fill(waiting).await {
                failed.push((waiting.book, why));
            }
        }
        Ok(failed)
    }

    /// What one thing cannot give does not keep the other back.
    async fn fill(&self, waiting: Unfilled) -> Result<(), LibraryError> {
        let Unfilled { scope, book, .. } = waiting;
        let found = self.books.book(&scope, book).await?;
        let found = found.ok_or(StoreError::NotFound)?;
        let pdf = self.files.file(&scope, &found.hash).await?;
        let end = Instant::now() + self.reading;
        let mut reading = Reading::open(self.reader.as_ref(), &pdf, end)?;
        let labels = match waiting.labels {
            true => self.fill_labels(&scope, book, &mut reading).await,
            false => Ok(()),
        };
        if waiting.sections {
            let sections = reading.sections()?.ok_or(PdfError::Lost)?;
            self.books.set_sections(&scope, book, &sections).await?;
        }
        labels
    }

    async fn fill_labels(
        &self,
        scope: &Scope,
        book: BookId,
        reading: &mut Reading<'_>,
    ) -> Result<(), LibraryError> {
        let labels = reading.labels()?.ok_or(PdfError::Lost)?;
        Ok(self.books.set_labels(scope, book, &labels).await?)
    }
}
