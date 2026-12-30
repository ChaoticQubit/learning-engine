use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A [`Uuid`] that knows what it names, so two kinds of id do not mix.
///
/// ```compile_fail,E0308
/// fn swap(book: contract::BookId) -> contract::QuestionId { book }
/// ```
#[derive(Serialize, Deserialize)]
#[serde(transparent, bound = "")]
pub struct Id<T> {
    uuid: Uuid,
    kind: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    pub const fn from_uuid(uuid: Uuid) -> Self {
        Self {
            uuid,
            kind: PhantomData,
        }
    }

    pub const fn uuid(self) -> Uuid {
        self.uuid
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.uuid == other.uuid
    }
}

impl<T> Eq for Id<T> {}

impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.uuid.cmp(&other.uuid)
    }
}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.uuid.hash(state);
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({})", self.uuid)
    }
}

/// Makes the type of each id and the marker that keeps it apart from the others.
macro_rules! ids {
    ($($id:ident marks $kind:ident,)+) => {
        /// The markers, which never exist as values. They live in a module of their
        /// own, so names such as `Book` stay free for the real types.
        pub mod kind {
            $(pub enum $kind {})+
        }

        $(pub type $id = Id<kind::$kind>;)+
    };
}

ids! {
    TenantId marks Tenant,
    LearnerId marks Learner,
    BookId marks Book,
    CaptureId marks Capture,
    HighlightId marks Highlight,
    QuestionId marks Question,
    ConceptId marks Concept,
    NoteId marks Note,
    JobId marks Job,
    AnswerId marks Answer,
    EntryId marks Entry,
    FactId marks Fact,
    PieceId marks Piece,
}
