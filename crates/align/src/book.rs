use std::ops::Range;

use contract::{CharRange, PageIndex};
use text::{Spelled, spelled};

use crate::choose::{candidates, decide};
use crate::found::Found;
use crate::index::Index;
use crate::judge::Judge;
use crate::letters::Letters;

/// The texts of all pages of a book, ready to tell which page a reading shows.
pub struct BookText {
    pages: Vec<Box<str>>,
    index: Index,
}

impl BookText {
    pub fn new(pages: Vec<String>) -> Self {
        let pages: Vec<Box<str>> = pages.into_iter().map(String::into_boxed_str).collect();
        let bytes = pages.iter().map(|page| page.len()).sum();
        let letters = pages.iter().map(|page| Letters::of_page(page).signs);
        let index = Index::new(letters, bytes);
        Self { pages, index }
    }

    /// The page that the words in `read`, in the order they were read, stand on.
    pub fn page_of(&self, read: &[&str]) -> Found {
        self.found(read, None)
    }

    /// Like `page_of`, and looks around the page found last as well. That page
    /// decides only between pages that the words fit equally well.
    pub fn page_near(&self, read: &[&str], last: PageIndex) -> Found {
        self.found(read, Some(last.get()))
    }

    /// How many words a page has, as [`PageMatch::words_of`] numbers them. A word
    /// cut by a hyphen at a line end is one.
    ///
    /// [`PageMatch::words_of`]: crate::PageMatch::words_of
    pub fn word_count(&self, page: PageIndex) -> Option<u32> {
        Some(self.words_of(page)?.len() as u32)
    }

    /// The characters of a page from the start of the first of `words` to the
    /// end of the last. Nothing when the page does not have them all.
    pub fn chars_of(&self, page: PageIndex, words: Range<u32>) -> Option<CharRange> {
        let all = self.words_of(page)?;
        let wanted = all.get(words.start as usize..words.end as usize)?;
        CharRange::new(wanted.first()?.start, wanted.last()?.end).ok()
    }

    fn words_of(&self, page: PageIndex) -> Option<Vec<Spelled>> {
        self.pages
            .get(page.get() as usize)
            .map(|text| spelled(text))
    }

    fn found(&self, read: &[&str], last: Option<u32>) -> Found {
        let judge = Judge {
            pages: &self.pages,
            read: Letters::of_read(read),
            words: read.len(),
        };
        let ranked = self.index.ranked(&judge.read.signs);
        let pages = candidates(&ranked, last, self.index.pages());
        let judged = pages.into_iter().map(|page| judge.page(page));
        decide(judged.collect(), judge.read.signs.len(), last)
    }
}
