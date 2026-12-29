use std::ops::Range;

use super::baseline::TextLine;
use super::ends::Ends;
use super::ink::Ink;
use super::numbers::margin as number;
use super::quantile::{median, middle};
use super::reading::{Point, ReadLine};
use super::underline::Run;
use super::upright::{Upright, uprights};

/// The margin lines that one frame shows: the words beside each and the two
/// ends of its stroke.
#[derive(Default)]
pub(crate) struct MarginLines {
    pub(crate) runs: Vec<Run>,
    pub(crate) strokes: Vec<(Range<u32>, [Point; 2])>,
}

/// An upright stroke with the lines of text that it stands beside.
struct Beside {
    stroke: Upright,
    lines: Vec<usize>,
    /// The bars at its ends, in letter heights.
    bars: [f32; 4],
    /// Whether the print lies to its right.
    print_right: bool,
    /// How far the print is from it, in letter heights.
    apart: f32,
}

pub(crate) fn margin_lines(ink: &Ink, lines: &[TextLine], read: &[ReadLine]) -> MarginLines {
    let letter = middle(lines.iter().map(|line| line.letter).collect());
    if letter <= 0.0 {
        return MarginLines::default();
    }
    let found: Vec<Beside> = uprights(ink, lines, letter)
        .into_iter()
        .filter_map(|stroke| beside(ink, lines, stroke, letter))
        .collect();
    let usual = median(lines.iter().map(|line| line.letter).collect()).unwrap_or(letter);
    let mut marks = MarginLines::default();
    for one in found.iter().filter(|one| !twin(&found, one, usual)) {
        if is_mark(one, one.stroke.height() / letter) {
            add(&mut marks, one, lines, read);
        }
    }
    marks
}

fn beside(ink: &Ink, lines: &[TextLine], stroke: Upright, letter: f32) -> Option<Beside> {
    let ends = Ends {
        ink,
        stroke: &stroke,
        letter,
    };
    let [right, left] = sides(lines, &stroke, letter);
    let apart = |side: &[(usize, f32)]| {
        let far = side.iter().map(|x| x.1).collect::<Vec<_>>();
        if far.is_empty() {
            number::NOWHERE
        } else {
            middle(far) / letter
        }
    };
    let lean = ends.lean().clamp(-1.0, 1.0);
    let print_right = apart(&right) - number::LEAN_GAIN * lean <= apart(&left);
    let side = if print_right { right } else { left };
    let mut near: Vec<usize> = side.iter().map(|x| x.0).collect();
    near.sort_by(|&a, &b| {
        let row = |i: usize| lines[i].point(0.0, 0.0)[1];
        row(a).total_cmp(&row(b))
    });
    if near.is_empty() {
        return None;
    }
    let bars = ends.bars();
    Some(Beside {
        apart: apart(&side),
        bars,
        lines: near,
        print_right,
        stroke,
    })
}

/// The lines to the right and to the left of a stroke, each with how far it
/// is from it.
fn sides(lines: &[TextLine], stroke: &Upright, letter: f32) -> [Vec<(usize, f32)>; 2] {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let (Some(first), Some(last)) = (line.words.first(), line.words.last()) else {
            continue;
        };
        let start = first[0] + number::FIRST_INSET * line.letter;
        let end = last[1] - number::LAST_INSET * line.letter;
        right.extend(gap(line, stroke, start, letter).map(|d| (i, d)));
        left.extend(gap(line, stroke, end, letter).map(|d| (i, -d)));
    }
    [nearest(right, letter), nearest(left, letter)]
}

/// How far to the right of the stroke the place `u` of a line lies, for the
/// lines whose rows the stroke passes. Negative where the line is to the left.
fn gap(line: &TextLine, stroke: &Upright, u: f32, letter: f32) -> Option<f32> {
    let [x, y] = line.point(u, -number::MIDDLE_OF_LETTERS * line.letter);
    let past = number::PAST_ENDS * letter;
    let passed = y >= stroke.top - past && y <= stroke.foot + past;
    passed.then(|| x - stroke.column(y))
}

/// The lines on one side that are not far behind the nearest of them.
fn nearest(mut side: Vec<(usize, f32)>, letter: f32) -> Vec<(usize, f32)> {
    let [from, to] = number::SIDE.map(|s| s * letter);
    side.retain(|x| x.1 > from && x.1 < to);
    let least = side.iter().map(|x| x.1).fold(f32::MAX, f32::min);
    side.retain(|x| x.1 < least + number::BEHIND * letter);
    side
}

/// Two equal uprights side by side are the frame of a picture.
fn twin(all: &[Beside], one: &Beside, letter: f32) -> bool {
    let [close, near, far] = [number::EQUAL, number::APART_LEAST, number::APART_MOST];
    all.iter().any(|other| {
        let (a, b) = (&one.stroke, &other.stroke);
        let apart = (a.column(a.top) - b.column(b.top)).abs();
        (a.top - b.top).abs() < close * letter
            && (a.foot - b.foot).abs() < close * letter
            && apart > near * letter
            && apart < far * letter
    })
}

fn is_mark(one: &Beside, tall: f32) -> bool {
    let [top_right, top_left, foot_right, foot_left] = one.bars;
    let away = if one.print_right {
        top_left.max(foot_left)
    } else {
        top_right.max(foot_right)
    };
    let both_long = top_right.max(top_left).min(foot_right.max(foot_left)) > number::LONG_BAR;
    let crossed =
        top_right.min(top_left) > number::CROSSED || foot_right.min(foot_left) > number::CROSSED;
    let [close, far] = number::DOUBTFUL_APART;
    let doubtful = (one.apart < close || one.apart > far) && tall < number::SURE_HEIGHT;
    away <= number::AWAY_BAR && !both_long && !crossed && !doubtful
}

/// Adds the words beside a stroke: all from the first to the last of them
/// where few are missing between.
fn add(marks: &mut MarginLines, one: &Beside, lines: &[TextLine], read: &[ReadLine]) {
    let mut words: Vec<u32> = one
        .lines
        .iter()
        .flat_map(|&i| &read[lines[i].source].words)
        .filter_map(|word| word.page_word)
        .collect();
    words.sort_unstable();
    words.dedup();
    let (Some(&first), Some(&last)) = (words.first(), words.last()) else {
        return;
    };
    let few = (words.len() as f32) * number::HOLES + number::HOLES_MORE;
    let part = if ((last - first) as f32) < few {
        first..last + 1
    } else {
        longest_stretch(&words)
    };
    let ends = [one.stroke.top, one.stroke.foot].map(|row| [one.stroke.column(row), row]);
    marks.strokes.push((part.clone(), ends));
    marks.runs.push((part, one.stroke.fill));
}

/// The longest unbroken stretch of sorted word numbers.
fn longest_stretch(words: &[u32]) -> Range<u32> {
    let stretches = words.chunk_by(|a, b| a + 1 == *b);
    let longest = stretches.max_by_key(|stretch| stretch.len()).unwrap_or(&[]);
    let first = longest.first().copied().unwrap_or(0);
    first..first + longest.len() as u32
}
