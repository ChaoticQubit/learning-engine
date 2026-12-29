use contract::PageIndex;
use gateway_pdf::{LongestSide, PageWords, PdfDocument, PdfError, Picture};
use hayro::hayro_interpret::InterpreterCache;
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::page::Page;

use crate::page_words::page_words;
use crate::picture::draw;
use crate::shielded::shielded;

/// The longest side of a page in points that is read or drawn.
const MAX_PAGE_SIDE: f64 = 20_000.0;

pub(crate) struct LocalDocument {
    pdf: Pdf,
}

impl LocalDocument {
    pub(crate) const fn new(pdf: Pdf) -> Self {
        Self { pdf }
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
        shielded(|| page_words(self.page(page)?, &InterpreterCache::new()))
    }

    fn picture(&self, page: PageIndex, longest_side: LongestSide) -> Result<Picture, PdfError> {
        shielded(|| draw(self.page(page)?, longest_side))
    }
}
