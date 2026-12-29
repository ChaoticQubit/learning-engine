use crate::PictureError;

pub(crate) const MAX_LONGEST_SIDE: u32 = 8_000;

/// The longest side of a picture in pixels, 1 to 8,000.
/// A caller cannot ask for a scale: a page may claim to be so wide
/// that the picture would take all memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LongestSide(u32);

impl LongestSide {
    pub fn new(side: u32) -> Result<Self, PictureError> {
        if !(1..=MAX_LONGEST_SIDE).contains(&side) {
            return Err(PictureError::LongestSide { side });
        }
        Ok(Self(side))
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}
