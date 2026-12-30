use std::collections::BTreeSet;

use capture::{Mark, MarkKind as Found};
use contract::{
    CaptureId, CharRange, HighlightId, MarkKind, MarkRanges, MarkWords, NewMark, PageIndex,
    Sureness,
};
use gateway_store::MOST_PAGE_MARKS;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::book::Book;

/// The most a highlight or a margin line is sure with too few good frames.
const UNSURE: f32 = 0.2;

/// The marks of a page as they are saved, the surest first where there are more
/// than a page holds.
pub(crate) fn new_marks(
    of: (CaptureId, PageIndex),
    book: &Book,
    found: &[Mark],
    few_frames: bool,
) -> Vec<NewMark> {
    let mut marks: Vec<NewMark> = found
        .iter()
        .filter_map(|mark| new_mark(of, book, mark, few_frames))
        .collect();
    let mut seen = BTreeSet::new();
    marks.retain(|mark| seen.insert(mark.id));
    marks.sort_by(|a, b| b.sure.get().total_cmp(&a.sure.get()));
    marks.truncate(MOST_PAGE_MARKS);
    marks
}

/// Nothing for a mark whose words the page does not have.
fn new_mark(
    (video, page): (CaptureId, PageIndex),
    book: &Book,
    mark: &Mark,
    few_frames: bool,
) -> Option<NewMark> {
    let ranges: Vec<CharRange> = mark
        .words
        .iter()
        .filter_map(|words| book.index.chars_of(page, words.clone()))
        .take(contract::MOST_RANGES)
        .collect();
    let text = book.texts.get(page.get() as usize)?;
    let words: Vec<String> = ranges.iter().map(|range| slice(text, *range)).collect();
    let words = MarkWords::try_from(words.join(" ")).ok()?;
    let (kind, sure) = match (mark.kind, few_frames) {
        (Found::Underline, _) => (MarkKind::Underline, mark.sure),
        (Found::Highlight, false) => (MarkKind::Highlight, mark.sure),
        (Found::Highlight, true) => (MarkKind::Highlight, mark.sure.min(UNSURE)),
        (Found::MarginLine, false) => (MarkKind::MarginLine, mark.sure),
        (Found::MarginLine, true) => (MarkKind::MarginLine, mark.sure.min(UNSURE)),
    };
    let ranges = MarkRanges::try_from(ranges).ok()?;
    Some(NewMark {
        id: id(video, page, kind, &ranges),
        kind,
        ranges,
        words,
        sure: Sureness::try_from(sure.clamp(0.0, 1.0)).ok()?,
    })
}

fn slice(text: &str, range: CharRange) -> String {
    let length = range.end().saturating_sub(range.start()) as usize;
    text.chars()
        .skip(range.start() as usize)
        .take(length)
        .collect()
}

/// The same for the same video, book page, kind and ranges, so that a page read
/// again gives the same rows, and another one on another page.
fn id(video: CaptureId, page: PageIndex, kind: MarkKind, ranges: &MarkRanges) -> HighlightId {
    let mut hash = Sha256::new();
    hash.update(video.uuid().as_bytes());
    hash.update(page.get().to_le_bytes());
    hash.update([kind as u8]);
    for range in ranges.as_slice() {
        hash.update(range.start().to_le_bytes());
        hash.update(range.end().to_le_bytes());
    }
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash.finalize()[..16]);
    HighlightId::from_uuid(Uuid::from_bytes(bytes))
}
