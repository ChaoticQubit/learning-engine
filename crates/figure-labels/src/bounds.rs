use gateway_pdf::{Frame, MOST_COVERS};

/// The most labels of one call.
pub const MOST_LABELS: usize = MOST_COVERS;

/// The most words of a reading of a figure. A picture with more is a page of
/// text.
pub const MOST_FIGURE_WORDS: usize = 3_000;

/// The most letters and digits of a label.
pub const LONGEST_LABEL: usize = 120;

/// How the picture that was read was drawn: what of the page, as
/// `gateway_pdf::Part::on` clips it, and how wide in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub frame: Frame,
    pub width: u32,
}

/// Why a label has no place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotFound,
    MoreThanOnce,
    /// It stands only as, or also as, a part of a longer label.
    PartOfLonger,
    /// Read with doubt, turned, cut off, or nearly read a second time.
    TooUnsure,
    /// Two of the labels asked for have the same letters.
    SameAsAnother,
    /// Its cover would reach into another placed label, or that one into it.
    Crowded,
}

/// The most runs of words that are followed in one reading.
pub const MOST_RUNS: usize = 100_000;

/// The reading or the list of labels is over its bound, or its words stand so
/// thick that there are more runs of them than [`MOST_RUNS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooMuch;
