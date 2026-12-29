use std::fmt;
use std::marker::PhantomData;

use crate::PictureError;

/// What one pixel of a [`Picture`] holds. It is part of the type of a picture,
/// so that one kind cannot be read as the other.
pub trait PixelKind {
    const BYTES_PER_PIXEL: u64;
}

/// Red, green, blue and alpha, a byte for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour;

/// One byte, from black to white.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grey;

impl PixelKind for Colour {
    const BYTES_PER_PIXEL: u64 = 4;
}

impl PixelKind for Grey {
    const BYTES_PER_PIXEL: u64 = 1;
}

/// The pixels of a picture, rows from the top.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture<K = Colour> {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    kind: PhantomData<K>,
}

impl<K: PixelKind> Picture<K> {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, PictureError> {
        if width == 0 || height == 0 {
            return Err(PictureError::NoSide);
        }
        let area = u64::from(width) * u64::from(height);
        let needed = area.checked_mul(K::BYTES_PER_PIXEL);
        if needed != u64::try_from(pixels.len()).ok() {
            let bytes = pixels.len();
            return Err(PictureError::PixelCount {
                width,
                height,
                bytes,
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
            kind: PhantomData,
        })
    }
}

impl<K> Picture<K> {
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

impl<K> fmt::Debug for Picture<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Picture")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("bytes", &self.pixels.len())
            .finish()
    }
}
