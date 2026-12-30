use std::collections::BTreeSet;

use align::{Found, PageMatch};
use capture::{PageSpan, ReadLine, ReadWord};
use contract::Picture;
use gateway_ocr::{Languages, OcrError, Pixels, TextReader};

use crate::book::Book;
use crate::halt::Halt;

/// What was read in one picture, with no word of it matched to a page yet.
pub(crate) struct Text {
    pub(crate) lines: Vec<ReadLine>,
    words: Vec<String>,
}

/// Reads a picture. One that the reader cannot take gives no text; a reader
/// that cannot work at all ends the job.
pub(crate) fn read(reader: &dyn TextReader, picture: &Picture) -> Result<Text, Halt> {
    let reading = match reader.read(Pixels::Colour(picture), &Languages::default()) {
        Ok(reading) => reading,
        Err(why @ (OcrError::NoReader | OcrError::UnknownLanguage)) => {
            return Err(Halt::failed(why));
        }
        Err(_) => Default::default(),
    };
    let mut words = Vec::new();
    let lines = reading.lines().iter().map(|line| {
        let read = line.words().iter().map(|word| {
            words.push(word.text().to_owned());
            ReadWord {
                corners: word.corners().points(),
                page_words: None,
            }
        });
        ReadLine {
            corners: line.whole().corners().points(),
            words: read.collect(),
        }
    });
    let lines = lines.collect();
    Ok(Text { lines, words })
}

impl Text {
    pub(crate) fn found(&self, book: &Book) -> Found {
        let words: Vec<&str> = self.words.iter().map(String::as_str).collect();
        book.index.page_of(&words)
    }

    /// Puts on each read word the words of the page it stands for, and says how
    /// many words of the page were read. None when the text shows another page.
    pub(crate) fn number(&mut self, found: &Found, page: u32) -> u32 {
        let found: Option<&PageMatch> = match found {
            Found::One(found) if found.page().get() == page => Some(found),
            _ => None,
        };
        let mut seen = BTreeSet::new();
        let words = self.lines.iter_mut().flat_map(|line| &mut line.words);
        for (at, word) in words.enumerate() {
            let span = found.and_then(|found| found.words_of(at));
            word.page_words = span.and_then(PageSpan::of);
            seen.extend(word.page_words.into_iter().flat_map(PageSpan::words));
        }
        seen.len() as u32
    }
}
