use contract::{PageSize, Picture};

use crate::{Frame, PdfError};

/// The widest picture of a part in pixels.
pub const WIDEST_PART: u32 = 1_500;

/// The tallest picture of a part in pixels.
pub const TALLEST_PART: u32 = 4_000;

/// The most frames that are painted over in one picture.
pub const MOST_COVERS: usize = 500;

/// A frame of the page whose words must not be read in the picture. The one
/// asked about looks different from the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub frame: Frame,
    pub asked: bool,
}

/// What of a page to draw, how wide, and what of it to cover.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    frame: Frame,
    width: u32,
    covers: Vec<Cover>,
}

impl Part {
    /// `None` if the frame has no area, the width is 0 or over [`WIDEST_PART`]
    /// or there are over [`MOST_COVERS`] covers.
    pub fn new(frame: Frame, width: u32, covers: Vec<Cover>) -> Option<Self> {
        let fits =
            has_area(frame) && (1..=WIDEST_PART).contains(&width) && covers.len() <= MOST_COVERS;
        fits.then_some(Self {
            frame,
            width,
            covers,
        })
    }

    pub fn frame(&self) -> Frame {
        self.frame
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn covers(&self) -> &[Cover] {
        &self.covers
    }

    /// What of the frame lies on a page of this size, and how many pixels high
    /// its picture is. [`PdfError::NoSuchPart`] if nothing does or the picture
    /// would be over [`TALLEST_PART`] high.
    pub fn on(&self, page: PageSize) -> Result<(Frame, u32), PdfError> {
        let frame = self.frame;
        let (right, bottom) = (
            frame.right().min(page.width),
            frame.bottom().min(page.height),
        );
        let shown = Frame::new(frame.left(), frame.top(), right, bottom);
        let shown = shown.filter(|&shown| has_area(shown));
        let shown = shown.ok_or(PdfError::NoSuchPart)?;
        let tall = f64::from(shown.bottom() - shown.top());
        let wide = f64::from(shown.right() - shown.left());
        let height = (f64::from(self.width) * tall / wide).round().max(1.0);
        if height > f64::from(TALLEST_PART) {
            return Err(PdfError::NoSuchPart);
        }
        Ok((shown, height as u32))
    }
}

fn has_area(frame: Frame) -> bool {
    frame.left() < frame.right() && frame.top() < frame.bottom()
}

/// The answer for the picture of a part of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartPicture {
    Drawn(Picture),
    /// This reader does not draw parts.
    NotOffered,
}
