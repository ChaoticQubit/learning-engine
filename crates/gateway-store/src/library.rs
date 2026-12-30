use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use contract::{BookId, PageIndex, Scope, Timestamp};
use serde::{Deserialize, Serialize};

use crate::{InvalidContentHash, NewJob, StoreError, StoredSection, Unfilled};

/// The 32 bytes that tell one file from another, written as 64 small hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ContentHash([u8; 32]);

impl ContentHash {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl FromStr for ContentHash {
    type Err = InvalidContentHash;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        decoded(text.as_bytes())
            .map(Self)
            .ok_or_else(|| InvalidContentHash {
                text: text.to_owned(),
            })
    }
}

impl TryFrom<String> for ContentHash {
    type Error = InvalidContentHash;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<ContentHash> for String {
    fn from(hash: ContentHash) -> Self {
        hash.to_string()
    }
}

impl fmt::Display for ContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

fn decoded(text: &[u8]) -> Option<[u8; 32]> {
    if text.len() != 64 {
        return None;
    }
    let mut bytes = [0; 32];
    for (byte, &[high, low]) in bytes.iter_mut().zip(text.as_chunks::<2>().0) {
        *byte = digit(high)? << 4 | digit(low)?;
    }
    Some(bytes)
}

const fn digit(text: u8) -> Option<u8> {
    match text {
        b'0'..=b'9' => Some(text - b'0'),
        b'a'..=b'f' => Some(text - b'a' + 10),
        _ => None,
    }
}

/// A book of one learner. All of it, with its pages, is its content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    pub id: BookId,
    pub title: String,
    pub hash: ContentHash,
    pub added: Timestamp,
}

/// The text of one page of a book.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageText {
    pub page: PageIndex,
    pub text: String,
}

/// The books of each learner and the text of their pages. A write repeated with
/// the same id and content changes nothing, so it is safe to run again. The same
/// id with other content is `Duplicate`. Ids are unique for everyone: another
/// learner's is `Duplicate` when a call would create it, else unknown.
#[async_trait]
pub trait LibraryStore: Send + Sync {
    /// Saves the book, its pages and the `announce` jobs together, or nothing.
    /// Pages are content, `announce` is not, and no change saves no jobs. The
    /// same page twice counts once; two texts for one page are `Duplicate`, as
    /// is the hash of another book of this learner.
    async fn add_book(
        &self,
        scope: &Scope,
        book: &Book,
        pages: &[PageText],
        announce: &[NewJob],
    ) -> Result<(), StoreError>;

    /// The learner's books by `added`, then id.
    async fn books(&self, scope: &Scope) -> Result<Vec<Book>, StoreError>;

    /// `None` for an id the learner does not have.
    async fn book(&self, scope: &Scope, id: BookId) -> Result<Option<Book>, StoreError>;

    /// `NotFound` for an unknown book, and for a page the book does not have.
    async fn page(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
    ) -> Result<PageText, StoreError>;

    /// The number printed on each page, in page order. `None` where the file
    /// gives none, and everywhere while nobody has looked.
    async fn labels(&self, scope: &Scope, book: BookId) -> Result<Vec<Option<String>>, StoreError>;

    /// Keeps the labels, one for each page from the first, and that the file
    /// was looked at, all or nothing.
    async fn set_labels(
        &self,
        scope: &Scope,
        book: BookId,
        labels: &[Option<String>],
    ) -> Result<(), StoreError>;

    /// The sections in reading order. Empty when the file has none, and while
    /// nobody has looked.
    async fn sections(&self, scope: &Scope, book: BookId)
    -> Result<Vec<StoredSection>, StoreError>;

    /// Keeps these sections in place of those of before, and that the file was
    /// looked at, all or nothing.
    async fn set_sections(
        &self,
        scope: &Scope,
        book: BookId,
        sections: &[StoredSection],
    ) -> Result<(), StoreError>;

    /// Removes the book and all that hangs on it: pages, sections, questions
    /// with their answers, videos, marks and every file that nothing else
    /// names. Jobs stay. `NotFound` for an unknown book.
    async fn remove_book(&self, scope: &Scope, id: BookId) -> Result<(), StoreError>;

    /// The books of all learners whose file nobody has looked at for labels,
    /// for sections or for both.
    async fn unfilled(&self) -> Result<Vec<Unfilled>, StoreError>;
}
