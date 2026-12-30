use serde::{Deserialize, Serialize};
use uuid::Builder;

use crate::id::{BookId, Id, kind};
use crate::quote::{CharRange, Rect};
use crate::time::Timestamp;

impl Id<kind::Book> {
    /// The id made of `bytes`, for a book whose id follows from its content.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self::from_uuid(Builder::from_custom_bytes(bytes).into_uuid())
    }
}

/// A book as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookCard {
    pub id: BookId,
    pub title: String,
    pub added: Timestamp,
}

/// What adding a book tells. A book without text has no words to pick from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddedBook {
    pub book: BookCard,
    pub pages: u32,
    pub has_text: bool,
    /// The pages that could not be read, which have no text.
    #[serde(default)]
    pub pages_unread: u32,
}

/// One book with what is known only once it is opened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookView {
    pub book: BookCard,
    pub pages: u32,
}

/// How large a page is shown, in points, after rotation and cropping.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageSize {
    pub width: f32,
    pub height: f32,
}

/// The text of a page and where its words are, in reading order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageView {
    pub text: String,
    pub words: Vec<PageWord>,
}

/// A word of a page. `range` counts characters of the page text, not bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageWord {
    pub range: CharRange,
    pub place: Rect,
}
