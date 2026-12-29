use std::fmt;
use std::sync::Arc;

use contract::PageIndex;
use gateway_pdf::{PdfDocument, PdfReader};
use gateway_store::{ContentHash, PageText};
use sha2::{Digest, Sha256};

use crate::LibraryError;

/// The most bytes the file of a book may have.
pub const LARGEST_FILE: usize = 500_000_000;
const MOST_PAGES: u32 = 5000;

/// A file that has been read and is ready to be added.
pub struct ReadBook {
    pub(crate) pdf: Arc<[u8]>,
    pub(crate) hash: ContentHash,
    pub(crate) pages: Vec<PageText>,
    pub(crate) has_text: bool,
}

impl fmt::Debug for ReadBook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadBook")
            .field("hash", &self.hash)
            .field("pages", &self.pages.len())
            .finish_non_exhaustive()
    }
}

pub(crate) fn read_book(reader: &dyn PdfReader, pdf: Arc<[u8]>) -> Result<ReadBook, LibraryError> {
    if pdf.len() > LARGEST_FILE {
        return Err(LibraryError::FileTooLarge);
    }
    let document = reader.open(Arc::clone(&pdf))?;
    let (pages, has_text) = pages_of(document.as_ref())?;
    let hash = ContentHash::from_bytes(Sha256::digest(&pdf).into());
    Ok(ReadBook {
        pdf,
        hash,
        pages,
        has_text,
    })
}

/// The text of every page, and whether any page has a word. A page that cannot
/// be read has no text: one bad page must not cost the whole book.
fn pages_of(document: &dyn PdfDocument) -> Result<(Vec<PageText>, bool), LibraryError> {
    let count = document.page_count();
    if count == 0 {
        return Err(LibraryError::NoPages);
    }
    if count > MOST_PAGES {
        return Err(LibraryError::TooManyPages);
    }
    let mut has_text = false;
    let pages = (0..count).map(PageIndex::new).map(|page| {
        let text = document.words(page).map_or_else(
            |_| String::new(),
            |words| {
                has_text |= !words.words().is_empty();
                words.text().to_owned()
            },
        );
        PageText { page, text }
    });
    let pages = pages.collect();
    Ok((pages, has_text))
}
