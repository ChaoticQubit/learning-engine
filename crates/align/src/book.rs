use contract::PageIndex;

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
