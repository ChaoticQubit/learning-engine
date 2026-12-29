use std::sync::Arc;

use contract::PageIndex;

use crate::{LongestSide, PageWords, PdfError, Picture};

/// Opens PDF files.
/// Not async: a PDF is read on this machine, and the caller
/// moves the work to another thread.
pub trait PdfReader: Send + Sync {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError>;
}

/// One opened PDF file.
pub trait PdfDocument: Send + Sync {
    fn page_count(&self) -> u32;

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError>;

    /// The page as it is shown, after rotation and cropping.
    fn picture(&self, page: PageIndex, longest_side: LongestSide) -> Result<Picture, PdfError>;
}
