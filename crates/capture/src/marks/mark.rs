use std::ops::Range;

use super::agreement::{agreed, combine};
use super::baseline::lay_all;
use super::evidence::{Said, underline_evidence};
use super::highlight::highlights;
use super::ink::Ink;
use super::limits::check;
use super::margin::{MarginLines, margin_lines};
use super::measure::measure_all;
use super::numbers::paper;
use super::reading::{Corners, Frame, PageSpan, PageWords, Point, letter_of};
use super::underline::underlines;
use super::words::{Run, Words};
use crate::CaptureError;

/// What kind of marking a passage has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Underline,
    Highlight,
    MarginLine,
}

/// A marked passage of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub kind: MarkKind,
    /// The words of the page, as unbroken stretches in page order. There is
    /// more than one where the text beside a mark does not run on.
    pub words: Vec<Range<u32>>,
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
    let beside: Vec<_> = reads.iter().map(|r| r.margin.runs.as_slice()).collect();
    let marks = combine(
        underlines(&said, page.count),
        agreed(&highlighted),
        agreed(&beside),
    )
    .into_iter()
    .filter(|(_, words, _)| !words.numbers().all(|word| page.furniture.contains(&word)))
    .map(|(kind, words, sure)| Mark {
        kind,
        outline: match kind {
            MarkKind::MarginLine => with_stroke(frames, &reads, &words),
            _ => Outline::of(frames, &words),
        },
        words: words.0,
        sure,
    });
    Ok(marks.collect())
}

/// Where a mark shows on one of the frames that were given.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    pub frame: usize,
    pub words: Vec<Corners>,
    /// The two ends of the stroke of a margin line.
    pub stroke: Option<[Point; 2]>,
}

impl Outline {
    /// The marked words on the first frame that shows the most of them.
    pub(crate) fn of(frames: &[Frame<'_>], marked: &Words) -> Self {
        let mut best = Self {
            frame: 0,
            words: Vec::new(),
            stroke: None,
        };
        let mut most = 0;
        for (frame, shown) in frames.iter().enumerate() {
            let read = shown.lines.iter().flat_map(|line| &line.words);
            let mut inside: Vec<(PageSpan, Corners)> = read
                .filter_map(|w| Some((w.page_words?, w.corners)))
                .filter(|(span, _)| span.words().any(|word| marked.contains(word)))
                .collect();
            inside.sort_by_key(|x| x.0.words().start);
            let shown = inside.iter().flat_map(|x| x.0.words());
            let shows = shown.filter(|&word| marked.contains(word)).count();
            if shows > most {
                most = shows;
                best = Self {
                    frame,
                    words: inside.into_iter().map(|x| x.1).collect(),
                    stroke: None,
                };
            }
        }
        best
    }
}

/// What one frame shows of the words of the page.
struct FrameRead {
    under: Vec<Said>,
    highlighted: Vec<Run>,
    margin: MarginLines,
}

/// The outline on the frame that shows a stroke beside the words nearest to
/// these, the first of those that are as near.
fn with_stroke(frames: &[Frame<'_>], reads: &[FrameRead], words: &Words) -> Outline {
    let shown = reads.iter().enumerate().flat_map(|(frame, read)| {
        let strokes = read.margin.strokes.iter();
        strokes.map(move |(beside, ends)| (frame, beside, *ends))
    });
    let near = shown.filter(|(_, beside, _)| beside.shared(words) > 0);
    let apart = |beside: &Words| beside.count() + words.count() - 2 * beside.shared(words);
    match near.min_by_key(|(_, beside, _)| apart(beside)) {
        Some((frame, _, ends)) => Outline {
            frame,
            stroke: Some(ends),
            ..Outline::of(&frames[frame..=frame], words)
        },
        None => Outline::of(frames, words),
    }
}

fn read(frame: &Frame<'_>, count: u32) -> FrameRead {
    let ink = Ink::new(frame.picture, letter_of(frame.lines) * paper::LETTER_OF_BOX);
    let lines = lay_all(&ink, frame.lines);
    let measures = measure_all(&ink, &lines, frame.lines);
    FrameRead {
        under: underline_evidence(frame.lines, &measures),
        highlighted: highlights(frame.lines, &measures, count),
        margin: margin_lines(&ink, &lines, frame.lines),
    }
}
