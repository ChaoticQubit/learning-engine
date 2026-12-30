use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use contract::PageIndex;
use gateway_pdf::{PageWords, PdfDocument, PdfError, PdfReader, Reopening};
use gateway_store::{ContentHash, PageText, StoredSection};
use sha2::{Digest, Sha256};

use crate::LibraryError;

/// The most bytes the file of a book may have.
pub const LARGEST_FILE: usize = 500_000_000;
const MOST_PAGES: u32 = 5000;
/// The bytes of text that all pages of one book may have together.
pub(crate) const MOST_TEXT: usize = 100_000_000;
/// The time for reading all of one book.
pub(crate) const READING_TIME: Duration = Duration::from_secs(600);
/// A file that has been read and is ready to be added.
pub struct ReadBook {
    pub(crate) pdf: Arc<[u8]>,
    pub(crate) hash: ContentHash,
    pub(crate) pages: Pages,
}

/// The text of every page. A page that could not be read has none and is
/// counted in `unread`.
pub(crate) struct Pages {
    pub(crate) texts: Vec<PageText>,
    pub(crate) has_text: bool,
    pub(crate) unread: u32,
    /// `None` when they could not be asked for, so that it is done later.
    pub(crate) labels: Option<Vec<Option<String>>>,
    /// As `labels`.
    pub(crate) sections: Option<Vec<StoredSection>>,
}

impl fmt::Debug for ReadBook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadBook")
            .field("hash", &self.hash)
            .field("pages", &self.pages.texts.len())
            .finish_non_exhaustive()
    }
}

pub(crate) fn read_book(
    reader: &dyn PdfReader,
    pdf: Arc<[u8]>,
    time: Duration,
    most_text: usize,
) -> Result<ReadBook, LibraryError> {
    if pdf.len() > LARGEST_FILE {
        return Err(LibraryError::FileTooLarge);
    }
    let end = Instant::now() + time;
    let read = pages_of(reader, &pdf, end, most_text);
    in_time(end)?;
    let pages = read?;
    let hash = ContentHash::from_bytes(Sha256::digest(&pdf).into());
    Ok(ReadBook { pdf, hash, pages })
}

/// One bad page must not cost the whole book.
fn pages_of(
    reader: &dyn PdfReader,
    pdf: &Arc<[u8]>,
    end: Instant,
    most_text: usize,
) -> Result<Pages, LibraryError> {
    let mut book = Reading::open(reader, pdf, end)?;
    let count = book.page_count();
    if count == 0 {
        return Err(LibraryError::NoPages);
    }
    if count > MOST_PAGES {
        return Err(LibraryError::TooManyPages);
    }
    let mut pages = Pages {
        texts: Vec::new(),
        has_text: false,
        unread: 0,
        labels: None,
        sections: None,
    };
    let mut room = most_text;
    for page in (0..count).map(PageIndex::new) {
        in_time(end)?;
        let words = book.words(page)?;
        pages.unread += u32::from(words.is_none());
        pages.has_text |= words
            .as_ref()
            .is_some_and(|words| !words.words().is_empty());
        let text = words.map_or_else(String::new, |words| words.text().to_owned());
        room = room
            .checked_sub(text.len())
            .ok_or(LibraryError::TooMuchText)?;
        pages.texts.push(PageText { page, text });
    }
    pages.labels = book.labels().unwrap_or_default();
    pages.sections = book.sections().unwrap_or_default();
    Ok(pages)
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
pub(crate) struct Reading<'a>(Reopening<'a>);

impl<'a> Reading<'a> {
    pub(crate) fn open(
        reader: &'a dyn PdfReader,
        pdf: &'a Arc<[u8]>,
        end: Instant,
    ) -> Result<Self, LibraryError> {
        Ok(Self(Reopening::open(reader, pdf, end)?))
    }

    pub(crate) fn page_count(&self) -> u32 {
        self.0.document().page_count()
    }

    /// Refuses the book once its time is up.
    pub(crate) fn in_time(&self) -> Result<(), LibraryError> {
        in_time(self.0.end())
    }

    /// The words of `page`, if it can be read.
    fn words(&mut self, page: PageIndex) -> Result<Option<PageWords>, LibraryError> {
        Ok(self.asked(|document| document.words(page))?.ok())
    }

    /// A page the file cannot number has no label. A lost document may number
    /// it another time.
    pub(crate) fn labels(&mut self) -> Result<Option<Vec<Option<String>>>, LibraryError> {
        let mut labels = Vec::new();
        for page in (0..self.page_count()).map(PageIndex::new) {
            self.in_time()?;
            match self.asked(|document| document.label(page))? {
                Err(PdfError::Lost) => return Ok(None),
                label => labels.push(label.ok().flatten()),
            }
        }
        Ok(Some(labels))
    }

    /// A book is given up as too slow when its time is up, whatever lost the
    /// document.
    pub(crate) fn asked<T>(
        &mut self,
        ask: impl Fn(&dyn PdfDocument) -> Result<T, PdfError>,
    ) -> Result<Result<T, PdfError>, LibraryError> {
        let answer = self.0.ask(ask);
        answer.or_else(|why| {
            self.in_time()?;
            Err(why.into())
        })
    }
}
