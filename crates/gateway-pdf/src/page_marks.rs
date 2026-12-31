use std::fmt;

use contract::PageSize;

use crate::Frame;

/// The most marks a page may have to be read.
pub const MOST_MARKS: usize = 50_000;

/// The most letters a page may have to be read, copies counted.
pub const MOST_LETTERS: usize = 100_000;

/// The most characters the text of one letter may hold. The longest that one
/// character of Unicode stands for is 18.
pub const MOST_LETTER_CHARS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Picture,
    Stroke,
    Fill,
}

/// Something drawn that is not a letter, cut to what of it can be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub kind: MarkKind,
    pub frame: Frame,
}

/// Where a letter stands on its line. `along` is the direction of writing, of
/// length 1, and `advance` how far the letter moves the writing on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Baseline {
    pub start: (f32, f32),
    pub along: (f32, f32),
    pub advance: f32,
}

/// One letter as shown. `text` is empty for one that cannot be read, a single
/// space for white space and several characters for joined letters.
#[derive(Clone, PartialEq)]
pub struct Letter {
    pub text: String,
    pub frame: Frame,
    /// The size of the font in points.
    pub size: f32,
    pub baseline: Baseline,
}

/// What stands on one page, in the order the file draws it.
#[derive(Clone, PartialEq)]
pub struct Marked {
    size: PageSize,
    letters: Vec<Letter>,
    marks: Vec<Mark>,
}

impl Marked {
    /// `None` if there are too many of either, a frame ends outside the page or
    /// a number of the page or of a letter is not finite.
    pub fn new(size: PageSize, letters: Vec<Letter>, marks: Vec<Mark>) -> Option<Self> {
        let inside = |frame: &Frame| frame.right() <= size.width && frame.bottom() <= size.height;
        let fits = size.width.is_finite()
            && size.height.is_finite()
            && letters.len() <= MOST_LETTERS
            && marks.len() <= MOST_MARKS
            && letters
                .iter()
                .all(|letter| inside(&letter.frame) && finite(letter))
            && marks.iter().all(|mark| inside(&mark.frame));
        fits.then_some(Self {
            size,
            letters,
            marks,
        })
    }

    pub fn size(&self) -> PageSize {
        self.size
    }

    pub fn letters(&self) -> &[Letter] {
        &self.letters
    }

    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }
}

fn finite(letter: &Letter) -> bool {
    let Baseline {
        start,
        along,
        advance,
    } = letter.baseline;
    let numbers = [start.0, start.1, along.0, along.1, advance, letter.size];
    numbers.iter().all(|number| number.is_finite())
}

impl fmt::Debug for Marked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Marked")
            .field("size", &self.size)
            .field("letters", &self.letters.len())
            .field("marks", &self.marks.len())
            .finish()
    }
}

/// The answer for the marks of a page.
#[derive(Clone, Debug, PartialEq)]
pub enum PageMarks {
    Read(Marked),
    /// The page holds more than is read. The document answers on.
    TooMuch,
    /// This reader does not look.
    NotOffered,
}
