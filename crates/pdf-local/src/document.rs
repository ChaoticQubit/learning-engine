use std::sync::{Arc, OnceLock};

use contract::{LongestSide, PageIndex, Picture};
use gateway_pdf::{Outline, PageWords, PdfDocument, PdfError};
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::page::Page;

use crate::outline::outline;
use crate::page_labels::PageLabels;
use crate::picture::draw;
use crate::shielded::shielded;
use crate::word_thread::WordThread;

/// The longest side of a page in points that is read or drawn.
const MAX_PAGE_SIDE: f64 = 20_000.0;

pub(crate) struct LocalDocument {
    pdf: Arc<Pdf>,
    reader: WordThread,
    /// Read when the first label is asked for.
    labels: OnceLock<PageLabels>,
}

impl LocalDocument {
    pub(crate) fn new(pdf: Pdf) -> Result<Self, PdfError> {
        let pdf = Arc::new(pdf);
        let reader = WordThread::start(Arc::clone(&pdf))?;
        let labels = OnceLock::new();
        Ok(Self {
            pdf,
            reader,
            labels,
        })
    }

    fn missing(&self, page: PageIndex) -> PdfError {
        PdfError::NoSuchPage {
            page,
            count: self.page_count(),
        }
    }

    /// The page, if it is there and of a size the library can take.
    fn page(&self, index: PageIndex) -> Result<&Page<'_>, PdfError> {
        let missing = self.missing(index);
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

    fn label(&self, page: PageIndex) -> Result<Option<String>, PdfError> {
        shielded(|| {
            if page.get() >= self.page_count() {
                return Err(self.missing(page));
            }
            let labels = self.labels.get_or_init(|| PageLabels::read(&self.pdf));
            Ok(labels.of(page.get()))
        })
    }

    fn outline(&self) -> Result<Outline, PdfError> {
        shielded(|| outline(&self.pdf))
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
