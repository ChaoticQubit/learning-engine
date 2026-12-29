use std::sync::Arc;
use std::time::Duration;

use gateway_ocr::{Languages, OcrError, Pixels, Reading, TextReader};

use super::bmp::bmp;
use super::recognize::recognize;
use super::turn::Turn;
use super::warm::warm_picture;

/// How long a reading may take unless the caller says otherwise. The first one
/// after an installation takes up to a minute.
const LONGEST_WAIT: Duration = Duration::from_secs(120);

/// Reads text with the Vision framework of Apple, on this device.
#[derive(Debug)]
pub struct AppleReader {
    limit: Duration,
    turn: Arc<Turn>,
}

impl AppleReader {
    /// A reader whose calls give up after `limit`.
    pub fn new(limit: Duration) -> Self {
        Self {
            limit,
            turn: Arc::default(),
        }
    }
}

impl Default for AppleReader {
    fn default() -> Self {
        Self::new(LONGEST_WAIT)
    }
}

impl TextReader for AppleReader {
    fn read(&self, pixels: Pixels<'_>, languages: &Languages) -> Result<Reading, OcrError> {
        pixels.check()?;
        let size = (pixels.width(), pixels.height());
        let encoded = bmp(pixels);
        let tags = languages.tags().to_vec();
        self.turn
            .run(self.limit, move || recognize(&encoded, size, &tags))
    }

    fn warm_up(&self) -> Result<(), OcrError> {
        let picture = warm_picture().ok_or(OcrError::Failed)?;
        let read = self.read(Pixels::from(&picture), &Languages::default());
        read.map(drop)
    }
}
