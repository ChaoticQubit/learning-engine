use contract::{Colour, Grey, Picture};

use crate::OcrError;

/// The longest side of a picture that is read, in pixels.
pub const MOST_SIDE: u32 = 10_000;

/// The most pixels of a picture that is read. A photo of 48 megapixels fits.
pub const MOST_PIXELS: u64 = 50_000_000;

/// The picture to read, grey or colour. It should be upright.
#[derive(Clone, Copy, Debug)]
pub enum Pixels<'a> {
    Grey(&'a Picture<Grey>),
    Colour(&'a Picture<Colour>),
}

impl Pixels<'_> {
    pub fn width(&self) -> u32 {
        match self {
            Self::Grey(picture) => picture.width(),
            Self::Colour(picture) => picture.width(),
        }
    }

    pub fn height(&self) -> u32 {
        match self {
            Self::Grey(picture) => picture.height(),
            Self::Colour(picture) => picture.height(),
        }
    }

    /// Every reader calls this before it reads.
    pub fn check(&self) -> Result<(), OcrError> {
        let (width, height) = (self.width(), self.height());
        let area = u64::from(width) * u64::from(height);
        if width.max(height) > MOST_SIDE || area > MOST_PIXELS {
            return Err(OcrError::TooLarge);
        }
        Ok(())
    }
}

impl<'a> From<&'a Picture<Grey>> for Pixels<'a> {
    fn from(picture: &'a Picture<Grey>) -> Self {
        Self::Grey(picture)
    }
}

impl<'a> From<&'a Picture<Colour>> for Pixels<'a> {
    fn from(picture: &'a Picture<Colour>) -> Self {
        Self::Colour(picture)
    }
}
