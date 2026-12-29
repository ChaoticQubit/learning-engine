use crate::{Languages, OcrError, Pixels, Reading};

/// Reads the text of pictures on this device.
/// Not async: the caller moves the work to another thread.
pub trait TextReader: Send + Sync {
    fn read(&self, pixels: Pixels<'_>, languages: &Languages) -> Result<Reading, OcrError>;

    /// Loads what the first reading would otherwise wait for. It may take a
    /// minute, so the caller runs it in the background.
    fn warm_up(&self) -> Result<(), OcrError> {
        Ok(())
    }
}
