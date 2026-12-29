use std::path::Path;

use crate::{ReadError, Word};

/// The gateway to whatever reads a page, linked in or in another program.
pub trait PageReader {
    /// Returns the words of the file with their boxes.
    fn read(&self, path: &Path) -> Result<Vec<Word>, ReadError>;
}
