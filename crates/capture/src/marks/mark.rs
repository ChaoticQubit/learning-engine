use std::ops::Range;

use super::agreement::{agreed, combine};
use super::baseline::lay_all;
use super::evidence::{Said, underline_evidence};
use super::highlight::highlights;
use super::ink::Ink;
use super::limits::check;
use super::measure::measure_all;
use super::numbers::paper;
use super::reading::{Corners, Frame, PageWords, letter_of};
use super::underline::{Run, underlines};
use crate::CaptureError;

/// What kind of marking a passage has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Underline,
    Highlight,
}

/// A marked passage of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub kind: MarkKind,
    pub words: Range<u32>,
    /// From 0 to 1.
    pub sure: f32,
    pub outline: Outline,
}

/// The marked passages of a page, from up to three frames of it. The pictures
/// are best made level with `flatten` first. Outlines are in the pixels of the
/// pictures given here.
pub fn find_marks(frames: &[Frame<'_>], page: &PageWords<'_>) -> Result<Vec<Mark>, CaptureError> {
    check(frames, page)?;
    let reads: Vec<_> = frames.iter().map(|f| read(f, page.count)).collect();
    let said: Vec<_> = reads.iter().flat_map(|r| r.under.iter().copied()).collect();
    let highlighted: Vec<_> = reads.iter().map(|r| r.highlighted.as_slice()).collect();
    let marks = combine(underlines(&said, page.count), agreed(&highlighted))
        .into_iter()
        .filter(|(_, words, _)| !words.clone().all(|word| page.furniture.contains(&word)))
        .map(|(kind, words, sure)| Mark {
            kind,
            outline: Outline::of(frames, &words),
            words,
            sure,
        });
    Ok(marks.collect())
}

/// Where a mark shows on one of the frames that were given.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    pub frame: usize,
    pub words: Vec<Corners>,
}

impl Outline {
    /// The words of a range on the first frame that shows the most of them.
    pub(crate) fn of(frames: &[Frame<'_>], range: &Range<u32>) -> Self {
        let mut best = Self {
            frame: 0,
            words: Vec::new(),
        };
        for (frame, shown) in frames.iter().enumerate() {
            let read = shown.lines.iter().flat_map(|line| &line.words);
            let mut inside: Vec<(u32, Corners)> = read
                .filter_map(|w| Some((w.page_word?, w.corners)))
                .filter(|(word, _)| range.contains(word))
                .collect();
            inside.sort_by_key(|x| x.0);
            if inside.len() > best.words.len() {
                let words = inside.into_iter().map(|x| x.1).collect();
                best = Self { frame, words };
            }
        }
        best
    }
}

/// What one frame shows of the words of the page.
struct FrameRead {
    under: Vec<Said>,
    highlighted: Vec<Run>,
}

fn read(frame: &Frame<'_>, count: u32) -> FrameRead {
    let ink = Ink::new(frame.picture, letter_of(frame.lines) * paper::LETTER_OF_BOX);
    let lines = lay_all(&ink, frame.lines);
    let measures = measure_all(&ink, &lines, frame.lines);
    FrameRead {
        under: underline_evidence(frame.lines, &measures),
        highlighted: highlights(frame.lines, &measures, count),
    }
}
