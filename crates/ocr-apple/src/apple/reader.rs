use gateway_ocr::{Languages, OcrError, Pixels, Reading, TextReader};

use super::bmp::bmp;
use super::recognize::recognize;

/// Reads text with the Vision framework of Apple, on this device.
#[derive(Debug, Default)]
pub struct AppleReader;

impl TextReader for AppleReader {
    fn read(&self, pixels: Pixels<'_>, languages: &Languages) -> Result<Reading, OcrError> {
        pixels.check()?;
        let size = (pixels.width(), pixels.height());
        recognize(&bmp(pixels), size, languages.tags())
    }
}
