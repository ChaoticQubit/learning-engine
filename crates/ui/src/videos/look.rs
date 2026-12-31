use std::collections::{BTreeMap, HashMap};

use contract::{BookId, HighlightId, Mark, MarkState, PageIndex};

use crate::error::BackendError;
use crate::videos::backend::VideoBackend;
use crate::videos::sureness::is_sure;

/// What the learner said of marks on this screen, over what the program holds.
pub type Said = HashMap<HighlightId, MarkState>;

/// The marks to look over, as they are listed.
#[derive(Clone, Debug, PartialEq)]
pub struct Looked {
    pub unsure: Vec<Mark>,
    /// The sure ones, by page of the book.
    pub pages: Vec<(PageIndex, Vec<Mark>)>,
}

pub fn of_pages(marks: &[Mark]) -> Looked {
    let (sure, unsure): (Vec<&Mark>, Vec<&Mark>) = marks.iter().partition(|mark| is_sure(mark));
    let mut pages: BTreeMap<u32, Vec<Mark>> = BTreeMap::new();
    for mark in sure {
        let on_page = pages.entry(mark.page.get()).or_default();
        on_page.push(mark.clone());
    }
    let pages = pages.into_iter();
    Looked {
        unsure: unsure.into_iter().cloned().collect(),
        pages: pages.map(|(page, of)| (PageIndex::new(page), of)).collect(),
    }
}

pub fn state_of(mark: &Mark, said: &Said) -> MarkState {
    said.get(&mark.found.id).copied().unwrap_or(mark.state)
}

/// The marks that questions are made for: every sure one that was not removed,
/// and an unsure one only once the learner kept it.
pub fn going<'a>(marks: &'a [Mark], said: &Said) -> Vec<&'a Mark> {
    let goes = |mark: &&Mark| match state_of(mark, said) {
        MarkState::Kept => true,
        MarkState::Waiting => is_sure(mark),
        MarkState::Removed => false,
    };
    marks.iter().filter(goes).collect()
}

/// How many unsure marks the learner has said nothing of.
pub fn not_sure_left(marks: &[Mark], said: &Said) -> usize {
    let open = |mark: &&Mark| !is_sure(mark) && state_of(mark, said) == MarkState::Waiting;
    marks.iter().filter(open).count()
}

/// Keeps the marks that go one by one, so that an unsure one that nobody
/// decided on stays waiting, and then asks for their questions.
pub async fn make_questions(
    backend: &dyn VideoBackend,
    book: BookId,
    marks: &[Mark],
    said: &Said,
) -> Result<(), BackendError> {
    for mark in going(marks, said) {
        if state_of(mark, said) == MarkState::Waiting {
            backend.keep_mark(mark.found.id).await?;
        }
    }
    backend.write_mark_questions(book).await
}
