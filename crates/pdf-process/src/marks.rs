//! [`PageMarks`] as it is sent: a header, and for a page that was read one
//! message of its letters and marks, numbers as their 4 bytes.

use contract::PageSize;
use gateway_pdf::{
    Baseline, Frame, Letter, MOST_LETTER_CHARS, MOST_LETTERS, MOST_MARKS, Mark, MarkKind, Marked,
    PageMarks,
};
use serde::{Deserialize, Serialize};

use crate::wire::sides;

#[derive(Serialize, Deserialize)]
pub(crate) enum Header {
    Read {
        width: f32,
        height: f32,
        letters: usize,
        marks: usize,
    },
    TooMuch,
    NotOffered,
}

const KINDS: [MarkKind; 3] = [MarkKind::Picture, MarkKind::Stroke, MarkKind::Fill];

pub(crate) fn header(marks: &PageMarks) -> Header {
    match marks {
        PageMarks::Read(page) => Header::Read {
            width: page.size().width,
            height: page.size().height,
            letters: page.letters().len(),
            marks: page.marks().len(),
        },
        PageMarks::TooMuch => Header::TooMuch,
        PageMarks::NotOffered => Header::NotOffered,
    }
}

pub(crate) fn pack(page: &Marked) -> Vec<u8> {
    let mut body = Vec::new();
    for letter in page.letters() {
        let length = u32::try_from(letter.text.len()).unwrap_or(u32::MAX);
        body.extend(length.to_le_bytes());
        body.extend(letter.text.as_bytes());
        let Baseline {
            start,
            along,
            advance,
        } = letter.baseline;
        let rest = [letter.size, start.0, start.1, along.0, along.1, advance];
        put(&mut body, &sides(letter.frame));
        put(&mut body, &rest);
    }
    for mark in page.marks() {
        body.push(mark.kind as u8);
        put(&mut body, &sides(mark.frame));
    }
    body
}

fn put(body: &mut Vec<u8>, numbers: &[f32]) {
    body.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
}

/// `None` unless the body is exactly this many letters and marks, and they are
/// a page that may be read.
pub(crate) fn unpack(size: PageSize, letters: usize, marks: usize, body: &[u8]) -> Option<Marked> {
    if letters > MOST_LETTERS || marks > MOST_MARKS {
        return None;
    }
    let mut body = Body(body);
    let letters = (0..letters).map(|_| body.letter()).collect::<Option<_>>()?;
    let marks = (0..marks).map(|_| body.mark()).collect::<Option<_>>()?;
    let page = Marked::new(size, letters, marks);
    page.filter(|_| body.0.is_empty())
}

/// What is left of a body to be read.
struct Body<'a>(&'a [u8]);

impl<'a> Body<'a> {
    fn take(&mut self, length: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some(taken)
    }

    fn four(&mut self) -> Option<[u8; 4]> {
        self.take(4)?.try_into().ok()
    }

    fn number(&mut self) -> Option<f32> {
        self.four().map(f32::from_le_bytes)
    }

    fn frame(&mut self) -> Option<Frame> {
        let (left, top) = (self.number()?, self.number()?);
        Frame::new(left, top, self.number()?, self.number()?)
    }

    fn letter(&mut self) -> Option<Letter> {
        let length = usize::try_from(u32::from_le_bytes(self.four()?)).ok()?;
        let text = str::from_utf8(self.take(length)?).ok()?;
        if text.chars().count() > MOST_LETTER_CHARS {
            return None;
        }
        let text = text.to_owned();
        let frame = self.frame()?;
        let size = self.number()?;
        let baseline = Baseline {
            start: (self.number()?, self.number()?),
            along: (self.number()?, self.number()?),
            advance: self.number()?,
        };
        Some(Letter {
            text,
            frame,
            size,
            baseline,
        })
    }

    fn mark(&mut self) -> Option<Mark> {
        let kind = *KINDS.get(usize::from(*self.take(1)?.first()?))?;
        let frame = self.frame()?;
        Some(Mark { kind, frame })
    }
}
