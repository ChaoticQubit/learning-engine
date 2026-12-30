use gateway_ocr::{Line, Reading, Span};

use crate::area::Area;
use crate::letters::letters;
use crate::picture::Sides;
use crate::{MOST_FIGURE_WORDS, TooMuch};

/// The least confidence of a word that a place is taken from.
const LEAST_CONFIDENCE: f32 = 0.5;

/// The steepest top edge of level text, as rise over run.
const MOST_SLOPE: f32 = 0.15;

/// The slopes of slanted text, from 30 to 60 degrees up or down.
const SLANTED: std::ops::RangeInclusive<f32> = 0.577..=1.732;

/// A word as it was read.
pub(crate) struct Seen {
    pub(crate) letters: String,
    pub(crate) area: Area,
    /// The height of its letters.
    pub(crate) tall: f32,
    /// Read with doubt, turned, cut off, or one of a line whose words miss some
    /// of its letters, which then stands as one word.
    pub(crate) unsure: bool,
    pub(crate) slanted: bool,
    /// The place of its line in the reading.
    pub(crate) line: usize,
}

pub(crate) fn seen(reading: &Reading, sides: Sides) -> Result<Vec<Seen>, TooMuch> {
    let lines = reading.lines().iter();
    let count: usize = lines.map(|line| line.words().len().max(1)).sum();
    if count > MOST_FIGURE_WORDS {
        return Err(TooMuch);
    }
    let lines = reading.lines().iter();
    let numbered = lines.enumerate().flat_map(|(number, line)| {
        let words = of_line(line, sides).into_iter();
        words.map(move |word| Seen {
            line: number,
            ..word
        })
    });
    Ok(numbered.collect())
}

/// The first and the last word reach as far as the line does, which may be
/// further than the reader puts the word.
fn of_line(line: &Line, sides: Sides) -> Vec<Seen> {
    let whole = word(line.whole(), sides);
    let mut words: Vec<Seen> = line.words().iter().map(|one| word(one, sides)).collect();
    let joined: String = words.iter().map(|one| one.letters.as_str()).collect();
    if joined != whole.letters {
        return vec![Seen {
            unsure: true,
            ..whole
        }];
    }
    if let Some(first) = words.first_mut() {
        first.area.left = first.area.left.min(whole.area.left);
    }
    if let Some(last) = words.last_mut() {
        last.area.right = last.area.right.max(whole.area.right);
    }
    words
}

fn word(span: &Span, sides: Sides) -> Seen {
    let points = span.corners().points();
    let [top_left, top_right, _, bottom_left] = points;
    let (run, rise) = (top_right[0] - top_left[0], top_right[1] - top_left[1]);
    let turned = run <= 0.0 || rise.abs() > run * MOST_SLOPE;
    let cut = points
        .iter()
        .any(|&[x, y]| x <= 0.0 || y <= 0.0 || x >= sides.wide || y >= sides.high);
    Seen {
        letters: letters(span.text()),
        area: Area::around(points),
        tall: (bottom_left[0] - top_left[0]).hypot(bottom_left[1] - top_left[1]),
        unsure: span.confidence() < LEAST_CONFIDENCE || turned || cut,
        slanted: SLANTED.contains(&(rise / run).abs()),
        line: 0,
    }
}
