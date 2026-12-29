//! What the two sides say to each other, besides the file and the pixels.

use contract::{CharRange, PageIndex, Rect};
use gateway_pdf::{PageWords, PdfError, ValueError, Word};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) enum Question {
    Label(PageIndex),
    Words(PageIndex),
    Picture(PageIndex, u32),
}

pub(crate) type Answer<T> = Result<T, Refusal>;

/// [`PdfError`] as it is sent.
#[derive(Serialize, Deserialize)]
pub(crate) enum Refusal {
    Damaged,
    Locked,
    NoSuchPage { page: PageIndex, count: u32 },
    PageTooLarge,
    Failed,
    Lost,
}

impl From<PdfError> for Refusal {
    fn from(error: PdfError) -> Self {
        match error {
            PdfError::Damaged => Self::Damaged,
            PdfError::Locked => Self::Locked,
            PdfError::NoSuchPage { page, count } => Self::NoSuchPage { page, count },
            PdfError::PageTooLarge => Self::PageTooLarge,
            PdfError::Lost => Self::Lost,
            _ => Self::Failed,
        }
    }
}

impl From<Refusal> for PdfError {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Damaged => Self::Damaged,
            Refusal::Locked => Self::Locked,
            Refusal::NoSuchPage { page, count } => Self::NoSuchPage { page, count },
            Refusal::PageTooLarge => Self::PageTooLarge,
            Refusal::Failed => Self::Failed,
            Refusal::Lost => Self::Lost,
        }
    }
}

/// [`PageWords`] as it is sent.
#[derive(Serialize, Deserialize)]
pub(crate) struct Text {
    text: String,
    words: Vec<(CharRange, Rect)>,
}

impl From<&PageWords> for Text {
    fn from(page: &PageWords) -> Self {
        let words = page.words().iter().map(|word| (word.range, word.place));
        Self {
            text: page.text().to_owned(),
            words: words.collect(),
        }
    }
}

impl TryFrom<Text> for PageWords {
    type Error = ValueError;

    fn try_from(sent: Text) -> Result<Self, ValueError> {
        let words = sent.words.into_iter();
        let words = words.map(|(range, place)| Word { range, place });
        Self::new(sent.text, words.collect())
    }
}

/// The sides of a picture. Its pixels follow as a message of their own.
#[derive(Serialize, Deserialize)]
pub(crate) struct Size {
    pub(crate) width: u32,
    pub(crate) height: u32,
}
