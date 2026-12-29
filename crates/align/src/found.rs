use contract::PageIndex;

use crate::passage::{Heard, Passage, passage};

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
    first: u32,
    confidence: f64,
    heard: Vec<Heard>,
}

impl PageMatch {
    pub(crate) fn new(page: u32, first: u32, confidence: f64, heard: Vec<Heard>) -> Self {
        Self {
            page: PageIndex::new(page),
            first,
            confidence,
            heard,
        }
    }

    /// The page that holds the most of the reading.
    pub fn page(&self) -> PageIndex {
        self.page
    }

    pub fn confidence(&self) -> f64 {
        self.confidence
    }

    /// The number on [`PageMatch::page`] of the word that the read word at
    /// `read` stands for: of several, the one with the most of its letters.
    /// Nothing when too few of them are there, or on the other page of two.
    pub fn word_of(&self, read: usize) -> Option<u32> {
        let slot = self.page.get() - self.first;
        self.heard.get(read)?.word(slot as usize)
    }

    /// The words of the page that the read words from `first` to `last`, both
    /// counted from 0, stand for. Nothing when too few of their letters are there.
    pub fn range_of(&self, first: usize, last: usize) -> Option<Passage> {
        passage(self.heard.get(first..=last)?, self.first)
    }
}
