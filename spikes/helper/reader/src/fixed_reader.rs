use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use gate::{PageReader, ReadError, Word};

const LIMIT: u64 = 64 * 1024;

/// Stands in for OCR: each word of a small text file gets a box from its place.
pub struct FixedReader;

impl PageReader for FixedReader {
    fn read(&self, path: &Path) -> Result<Vec<Word>, ReadError> {
        let text = small_text(path).map_err(|why| ReadError::Unreadable(why.to_string()))?;
        Ok(words(&text))
    }
}

fn small_text(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    File::open(path)?
        .take(LIMIT + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > LIMIT {
        return Err(io::Error::other("the page is over 64 KiB"));
    }
    Ok(text)
}

fn words(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    for (row, line) in (0..).zip(text.lines()) {
        let mut left = 0;
        for word in line.split_whitespace() {
            let width = 10 * word.chars().count() as u32;
            words.push(Word {
                text: word.to_owned(),
                left,
                top: 20 * row,
                width,
                height: 16,
            });
            left += width + 10;
        }
    }
    words
}
