//! Letters and marks of pages, written by hand.

use contract::PageSize;
use gateway_pdf::{Baseline, Frame, Letter, Mark, MarkKind, Marked};

pub const PAGE: PageSize = PageSize {
    width: 600.0,
    height: 800.0,
};

pub fn frame(left: f32, top: f32, right: f32, bottom: f32) -> Frame {
    Frame::new(left, top, right, bottom).expect("an ordered frame")
}

/// The letters of `text`, each half its size wide. `place` puts the letter
/// that starts `run` points along the line.
fn set(
    text: &str,
    size: f32,
    along: (f32, f32),
    place: impl Fn(f32) -> ((f32, f32), Frame),
) -> Vec<Letter> {
    let advance = size / 2.0;
    let letter = |(at, letter): (usize, char)| {
        let (start, frame) = place(advance * at as f32);
        Letter {
            text: letter.to_string(),
            frame,
            size,
            baseline: Baseline {
                start,
                along,
                advance,
            },
        }
    };
    text.chars().enumerate().map(letter).collect()
}

/// Letters on a baseline at `base`.
pub fn written(text: &str, left: f32, base: f32, size: f32) -> Vec<Letter> {
    set(text, size, (1.0, 0.0), |run| {
        let (start, top, bottom) = (left + run, base - size * 0.8, base + size * 0.2);
        ((start, base), frame(start, top, start + size / 2.0, bottom))
    })
}

/// Letters of a page that lies on its side: the text runs up from `bottom`.
pub fn written_up(text: &str, base: f32, bottom: f32, size: f32) -> Vec<Letter> {
    set(text, size, (0.0, -1.0), |run| {
        let (start, left, right) = (bottom - run, base - size * 0.8, base + size * 0.2);
        ((base, start), frame(left, start - size / 2.0, right, start))
    })
}

pub fn drawn(left: f32, top: f32, right: f32, bottom: f32) -> Mark {
    Mark {
        kind: MarkKind::Stroke,
        frame: frame(left, top, right, bottom),
    }
}

pub fn page(letters: Vec<Vec<Letter>>, marks: Vec<Mark>) -> Marked {
    Marked::new(PAGE, letters.concat(), marks).expect("a page that can be read")
}
