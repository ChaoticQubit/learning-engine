//! The marks the fake pages hold.

use contract::PageSize;
use gateway_pdf::{
    Baseline, Frame, Letter, MOST_LETTERS, MOST_MARKS, Mark, MarkKind, Marked, PdfError,
};

const SIZE: PageSize = PageSize {
    width: 612.0,
    height: 792.0,
};

fn frame(at: usize) -> Result<Frame, PdfError> {
    let step = (at % 5000) as f32 / 10.0;
    let frame = Frame::new(step, step + 0.1, step + 7.3, step + 9.7);
    frame.ok_or(PdfError::Failed)
}

fn letter(at: usize, text: &str) -> Result<Letter, PdfError> {
    let frame = frame(at)?;
    Ok(Letter {
        text: text.to_owned(),
        size: 9.96,
        baseline: Baseline {
            start: (frame.left(), frame.bottom() - 2.1),
            along: (0.6, -0.8),
            advance: 4.981,
        },
        frame,
    })
}

fn mark(at: usize) -> Result<Mark, PdfError> {
    let kinds = [MarkKind::Picture, MarkKind::Stroke, MarkKind::Fill];
    Ok(Mark {
        kind: kinds[at % 3],
        frame: frame(at)?,
    })
}

fn page(letters: Vec<Letter>, marks: usize) -> Result<Marked, PdfError> {
    let marks = (0..marks).map(mark).collect::<Result<_, _>>()?;
    Marked::new(SIZE, letters, marks).ok_or(PdfError::Failed)
}

/// An unreadable letter, joined letters, one of two bytes and each kind of mark.
pub(crate) fn two_of_each() -> Result<Marked, PdfError> {
    let texts = ["", "ffi", "é", " "];
    let letters = texts.iter().enumerate();
    let letters = letters.map(|(at, text)| letter(at, text));
    page(letters.collect::<Result<_, _>>()?, 3)
}

/// As many letters and marks as a page may hold.
pub(crate) fn heavy() -> Result<Marked, PdfError> {
    let letters = (0..MOST_LETTERS).map(|at| letter(at, "e"));
    page(letters.collect::<Result<_, _>>()?, MOST_MARKS)
}
