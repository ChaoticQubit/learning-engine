use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use contract::PageIndex;
use gateway_pdf::{PdfDocument, PdfError, PdfReader};
use gateway_store::{ContentHash, PageText};
use sha2::{Digest, Sha256};

use crate::LibraryError;

/// The most bytes the file of a book may have.
pub const LARGEST_FILE: usize = 500_000_000;
const MOST_PAGES: u32 = 5000;
/// The time for reading all of one book.
pub(crate) const READING_TIME: Duration = Duration::from_secs(600);
/// A page that loses its document each time costs two, so three such pages do
/// not refuse a book.
const MOST_REOPENINGS: u32 = 6;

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

pub(crate) fn read_book(
    reader: &dyn PdfReader,
    pdf: Arc<[u8]>,
    time: Duration,
) -> Result<ReadBook, LibraryError> {
    if pdf.len() > LARGEST_FILE {
        return Err(LibraryError::FileTooLarge);
    }
    let end = Instant::now() + time;
    let read = pages_of(reader, &pdf, end);
    in_time(end)?;
    let (pages, has_text) = read?;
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
fn pages_of(
    reader: &dyn PdfReader,
    pdf: &Arc<[u8]>,
    end: Instant,
) -> Result<(Vec<PageText>, bool), LibraryError> {
    let mut book = Reading::open(reader, pdf, end)?;
    let count = book.document.page_count();
    if count == 0 {
        return Err(LibraryError::NoPages);
    }
    if count > MOST_PAGES {
        return Err(LibraryError::TooManyPages);
    }
    let mut has_text = false;
    let mut pages = Vec::new();
    for page in (0..count).map(PageIndex::new) {
        in_time(end)?;
        let (text, has_words) = book.text(page)?;
        has_text |= has_words;
        pages.push(PageText { page, text });
    }
    Ok((pages, has_text))
}

/// Past `end` a book is refused, whatever else its reading says.
fn in_time(end: Instant) -> Result<(), LibraryError> {
    if Instant::now() < end {
        Ok(())
    } else {
        Err(LibraryError::TooSlow)
    }
}

/// A file while its pages are read.
struct Reading<'a> {
    reader: &'a dyn PdfReader,
    pdf: &'a Arc<[u8]>,
    document: Box<dyn PdfDocument>,
    reopenings: u32,
    end: Instant,
}

impl<'a> Reading<'a> {
    fn open(
        reader: &'a dyn PdfReader,
        pdf: &'a Arc<[u8]>,
        end: Instant,
    ) -> Result<Self, LibraryError> {
        Ok(Self {
            reader,
            pdf,
            document: reader.open_until(Arc::clone(pdf), end)?,
            reopenings: 0,
            end,
        })
    }

    /// The text of `page`, and whether it has a word. A document may be lost
    /// for a reason that is not the page, so the page is read once more.
    fn text(&mut self, page: PageIndex) -> Result<(String, bool), LibraryError> {
        let mut words = self.document.words(page);
        if matches!(words, Err(PdfError::Lost)) {
            self.reopen()?;
            words = self.document.words(page);
            if matches!(words, Err(PdfError::Lost)) {
                self.reopen()?;
            }
        }
        Ok(match words {
            Ok(words) => (words.text().to_owned(), !words.words().is_empty()),
            Err(_) => (String::new(), false),
        })
    }

    /// A lost document gives nothing more, so it is replaced by a new one.
    fn reopen(&mut self) -> Result<(), LibraryError> {
        in_time(self.end)?;
        if self.reopenings == MOST_REOPENINGS {
            return Err(PdfError::Lost.into());
        }
        self.reopenings += 1;
        self.document = self.reader.open_until(Arc::clone(self.pdf), self.end)?;
        Ok(())
    }
}
