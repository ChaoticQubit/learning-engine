use std::sync::Arc;
use std::time::Instant;

use contract::{LongestSide, PageIndex, Picture};

use crate::{PageWords, PdfError};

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

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError>;

    /// The page as it is shown, after rotation and cropping.
    fn picture(&self, page: PageIndex, longest_side: LongestSide) -> Result<Picture, PdfError>;
}
