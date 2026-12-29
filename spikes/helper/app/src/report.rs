use std::path::Path;

use gate::{PageReader, ReadError};

/// What the app does with a reader. It cannot tell where the reader lives.
pub fn report(reader: &dyn PageReader, page: &Path) -> Result<String, ReadError> {
    let words = reader.read(page)?;
    Ok(words
        .iter()
        .map(|word| {
            format!(
                "{} {},{} {}x{}\n",
                word.text, word.left, word.top, word.width, word.height
            )
        })
        .collect())
}
