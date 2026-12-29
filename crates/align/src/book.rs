use contract::PageIndex;

use crate::choose::{Judged, candidates, decide};
use crate::found::Found;
use crate::index::Index;
use crate::letters::Letters;
use crate::matching::matched;
use crate::passage::{Heard, Page};

/// The texts of all pages of a book, ready to tell which page a reading shows.
pub struct BookText {
    pages: Vec<Box<str>>,
    index: Index,
}

impl BookText {
    pub fn new(pages: Vec<String>) -> Self {
        let pages: Vec<Box<str>> = pages.into_iter().map(String::into_boxed_str).collect();
        let index = Index::new(pages.iter().map(|page| Letters::of_page(page).0.signs));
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
        let words = read.len();
        let read = Letters::of_read(read);
        let ranked = self.index.ranked(&read.signs);
        let pages = candidates(&ranked, last, self.index.pages());
        let judged = pages.into_iter().map(|page| self.judge(words, &read, page));
        decide(judged.collect(), read.signs.len(), last)
    }

    fn judge(&self, words: usize, read: &Letters, page: u32) -> Judged {
        let on_page = Page::new(&self.pages[page as usize]);
        let places = matched(&read.signs, &on_page.letters.signs);
        let pairs = read.signs.iter().zip(&places);
        let same = pairs
            .filter(|(sign, place)| place.is_some_and(|at| on_page.letters.signs[at] == **sign));
        Judged {
            page,
            same: same.count(),
            heard: Heard::all(words, read, &on_page, &places),
        }
    }
}
