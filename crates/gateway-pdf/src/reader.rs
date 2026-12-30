use std::sync::Arc;
use std::time::Instant;

use contract::{LongestSide, PageIndex, PageSize, Picture};

use crate::{Outline, PageMarks, PageWords, Part, PartPicture, PdfError};

/// The most characters of a page label.
pub const LONGEST_LABEL: usize = 32;

/// Opens PDF files.
/// Not async: a PDF is read on this machine, and the caller
/// moves the work to another thread.
pub trait PdfReader: Send + Sync {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError>;

    /// As `open`, and neither it nor a call on the document waits past `end`
    /// where the reader can stop its work. Past it the document is lost.
    fn open_until(&self, pdf: Arc<[u8]>, _end: Instant) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.open(pdf)
    }
}

/// One opened PDF file.
pub trait PdfDocument: Send + Sync {
    fn page_count(&self) -> u32;

    /// The number a viewer shows for the page, such as `xxii`. It has no
    /// control characters and is no longer than [`LONGEST_LABEL`]. `None` when
    /// the file labels no page here, and for a reader that does not look.
    fn label(&self, _page: PageIndex) -> Result<Option<String>, PdfError> {
        Ok(None)
    }

    /// The size of every page in page order, without drawing any. Empty for a
    /// reader that does not look.
    fn sizes(&self) -> Result<Vec<PageSize>, PdfError> {
        Ok(Vec::new())
    }

    /// The table of contents the file carries. Empty when it has none, and for
    /// a reader that does not look for one.
    fn outline(&self) -> Result<Outline, PdfError> {
        Ok(Outline::default())
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError>;

    /// The letters of the page and where everything else drawn on it stands,
    /// read without drawing it.
    fn marks(&self, _page: PageIndex) -> Result<PageMarks, PdfError> {
        Ok(PageMarks::NotOffered)
    }

    /// The page as it is shown, after rotation and cropping.
    fn picture(&self, page: PageIndex, longest_side: LongestSide) -> Result<Picture, PdfError>;

    /// One part of the page as it is shown, its covers painted over.
    fn picture_of(&self, _page: PageIndex, _part: &Part) -> Result<PartPicture, PdfError> {
        Ok(PartPicture::NotOffered)
    }
}
