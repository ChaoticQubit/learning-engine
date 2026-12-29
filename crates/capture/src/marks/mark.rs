use std::ops::Range;

use super::limits::check;
use super::reading::{Corners, Frame, PageWords};
use crate::CaptureError;

/// What kind of marking a passage has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Underline,
}

/// Where a mark shows on one of the frames that were given.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    pub frame: usize,
    pub words: Vec<Corners>,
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

/// The marked passages of a page, from up to three frames of it.
pub fn find_marks(frames: &[Frame<'_>], page: &PageWords<'_>) -> Result<Vec<Mark>, CaptureError> {
    check(frames, page)?;
    Ok(Vec::new())
}
