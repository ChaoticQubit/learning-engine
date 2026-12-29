use std::time::Duration;

use gateway_ocr::{Languages, OcrError, Pixels, Reading, TextReader};

/// Stands where the reader of Apple is on a system that has none.
#[derive(Debug, Default)]
pub struct AppleReader;

impl AppleReader {
    pub fn new(_limit: Duration) -> Self {
        Self
    }
}

impl TextReader for AppleReader {
    fn read(&self, _pixels: Pixels<'_>, _languages: &Languages) -> Result<Reading, OcrError> {
        Err(OcrError::NoReader)
    }

    fn warm_up(&self) -> Result<(), OcrError> {
        Err(OcrError::NoReader)
    }
}
