use contract::{CharRange, PageIndex, PageView, PageWord, Quote, Rect};

use crate::LibraryError;

/// The most characters a quote that is saved with a question may have.
const LONGEST_QUOTE: u32 = 2000;
/// Room for a dense page of a textbook, which is only asked about.
const LONGEST_ASKED: u32 = 12_000;

/// The words that `range` touches, each of them whole, with the text from the
/// first to the last and one box for each line.
pub fn quote(page: PageIndex, view: &PageView, range: CharRange) -> Result<Quote, LibraryError> {
    cut(page, view, range, LONGEST_QUOTE)
}

/// Like [`quote`], for words to ask about, which may be a whole page.
pub fn passage(page: PageIndex, view: &PageView, range: CharRange) -> Result<Quote, LibraryError> {
    cut(page, view, range, LONGEST_ASKED)
}

fn cut(
    page: PageIndex,
    view: &PageView,
    range: CharRange,
    longest: u32,
) -> Result<Quote, LibraryError> {
    let touched =
        |word: &&PageWord| word.range.start() < range.end() && word.range.end() > range.start();
    let words: Vec<&PageWord> = view.words.iter().filter(touched).collect();
    let whole = span(&words).ok_or(LibraryError::NoWords)?;
    let length = whole.end() - whole.start();
    if length > longest {
        return Err(LibraryError::PassageTooLong(longest));
    }
    let text = view.text.chars().skip(whole.start() as usize);
    Ok(Quote {
        text: text.take(length as usize).collect(),
        page,
        range: whole,
        boxes: line_boxes(&words),
    })
}

/// `None` without a word.
fn span(words: &[&PageWord]) -> Option<CharRange> {
    let start = words.iter().map(|word| word.range.start()).min()?;
    let end = words.iter().map(|word| word.range.end()).max()?;
    Some(CharRange::new(start, end).expect("a word ends after it starts"))
}

fn line_boxes(words: &[&PageWord]) -> Vec<Rect> {
    let lines = words.chunk_by(|first, second| on_one_line(first.place, second.place));
    let boxes = lines.filter_map(|line| line.iter().map(|word| word.place).reduce(around));
    boxes.collect()
}

fn on_one_line(first: Rect, second: Rect) -> bool {
    let shared = first.bottom().min(second.bottom()) - first.top().max(second.top());
    let lower = (first.bottom() - first.top()).min(second.bottom() - second.top());
    shared >= lower / 2.0 && second.left() > first.left()
}

/// The smallest box that holds both.
fn around(one: Rect, other: Rect) -> Rect {
    Rect::new(
        one.left().min(other.left()),
        one.top().min(other.top()),
        one.right().max(other.right()),
        one.bottom().max(other.bottom()),
    )
    .expect("a box around two boxes is a box")
}
