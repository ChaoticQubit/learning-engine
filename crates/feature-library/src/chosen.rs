use std::collections::BTreeMap;

use contract::{BookId, Scope, StudyScope};
use gateway_store::{Part, StoreError};

use crate::{Library, LibraryError, section_spans};

const MOST_CHOSEN: usize = 1_000;

/// What is chosen of one book.
#[derive(Default)]
struct OfBook {
    whole: bool,
    numbers: Vec<u32>,
}

impl Library {
    /// The places of each chosen book, one part for each, and another for what
    /// is chosen of its marks. Every section named has to be in the list of its
    /// book as it is now.
    pub async fn parts(
        &self,
        scope: &Scope,
        choice: &StudyScope,
    ) -> Result<Vec<Part>, LibraryError> {
        if choice.0.len() > MOST_CHOSEN {
            return Err(LibraryError::TooMuchChosen);
        }
        let mut parts = Vec::new();
        for ((book, marked), chosen) in by_book(choice) {
            let part = self.part(scope, book, chosen).await?;
            parts.push(Part { marked, ..part });
        }
        Ok(parts)
    }

    async fn part(
        &self,
        scope: &Scope,
        book: BookId,
        chosen: OfBook,
    ) -> Result<Part, LibraryError> {
        if self.books.book(scope, book).await?.is_none() {
            return Err(StoreError::NotFound.into());
        }
        let mut spans = Vec::new();
        if !chosen.numbers.is_empty() {
            let sections = self.books.sections(scope, book).await?;
            let found = section_spans(&sections, &chosen.numbers);
            spans = found.ok_or(LibraryError::SectionGone)?;
        }
        Ok(Part {
            book,
            spans: (!chosen.whole).then_some(spans),
            marked: false,
        })
    }
}

fn by_book(choice: &StudyScope) -> BTreeMap<(BookId, bool), OfBook> {
    let mut books: BTreeMap<(BookId, bool), OfBook> = BTreeMap::new();
    for chosen in &choice.0 {
        let of_book = books.entry((chosen.book, chosen.marked)).or_default();
        match chosen.section {
            Some(number) => of_book.numbers.push(number),
            None => of_book.whole = true,
        }
    }
    books
}
