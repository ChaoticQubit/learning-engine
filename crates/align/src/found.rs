use contract::PageIndex;

/// Which page a reading shows.
#[derive(Debug)]
pub enum Found {
    One(PageMatch),
    Several(Vec<PageMatch>),
    NoneFits,
}

/// A page that fits, with the share of the reading's letters that stand on it.
#[derive(Debug)]
pub struct PageMatch {
    page: PageIndex,
    confidence: f64,
}

impl PageMatch {
    pub(crate) fn new(page: u32, confidence: f64) -> Self {
        Self {
            page: PageIndex::new(page),
            confidence,
        }
    }

    pub fn page(&self) -> PageIndex {
        self.page
    }

    pub fn confidence(&self) -> f64 {
        self.confidence
    }
}
