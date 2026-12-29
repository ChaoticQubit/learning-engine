use std::fmt;

use crate::ValueError;

const BYTES_PER_PIXEL: u64 = 4;

/// The pixels of a page: red, green, blue and alpha for each, rows from the top.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Picture {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, ValueError> {
        if width == 0 || height == 0 {
            return Err(ValueError::NoSide);
        }
        let area = u64::from(width) * u64::from(height);
        let needed = area.checked_mul(BYTES_PER_PIXEL);
        if needed != u64::try_from(pixels.len()).ok() {
            let bytes = pixels.len();
            return Err(ValueError::PixelCount {
                width,
                height,
                bytes,
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Picture")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("bytes", &self.pixels.len())
            .finish()
    }
}
