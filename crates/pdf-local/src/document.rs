use std::sync::Arc;

use contract::{LongestSide, PageIndex, Picture};
use gateway_pdf::{PageWords, PdfDocument, PdfError};
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::page::Page;

use crate::picture::draw;
use crate::shielded::shielded;
use crate::word_thread::WordThread;

/// The longest side of a page in points that is read or drawn.
const MAX_PAGE_SIDE: f64 = 20_000.0;

pub(crate) struct LocalDocument {
    pdf: Arc<Pdf>,
    reader: WordThread,
}

impl LocalDocument {
    pub(crate) fn new(pdf: Pdf) -> Result<Self, PdfError> {
        let pdf = Arc::new(pdf);
        let reader = WordThread::start(Arc::clone(&pdf))?;
        Ok(Self { pdf, reader })
    }

    /// The page, if it is there and of a size the library can take.
    fn page(&self, index: PageIndex) -> Result<&Page<'_>, PdfError> {
        let missing = PdfError::NoSuchPage {
            page: index,
            count: self.page_count(),
        };
        let at = usize::try_from(index.get()).ok();
        let page = at.and_then(|at| self.pdf.pages().get(at)).ok_or(missing)?;
        let shown = page.intersected_crop_box();
        let fits = |side: f64| side > 0.0 && side <= MAX_PAGE_SIDE;
        if fits(shown.width()) && fits(shown.height()) {
            Ok(page)
        } else {
            Err(PdfError::PageTooLarge)
        }
    }
}

impl PdfDocument for LocalDocument {
    fn page_count(&self) -> u32 {
        u32::try_from(self.pdf.pages().len()).unwrap_or(u32::MAX)
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        shielded(|| {
            self.page(page)?;
            self.reader.words(page)
        })
    }

    fn picture(&self, page: PageIndex, longest_side: LongestSide) -> Result<Picture, PdfError> {
        shielded(|| draw(self.page(page)?, longest_side))
    }
}
