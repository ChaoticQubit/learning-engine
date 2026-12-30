use contract::BookId;

use crate::place::Place;

/// The place to write into the address when page `at` of `book` is read, if the
/// address still shows that book. A passage keeps its address on its own page,
/// and a book read on keeps its own on the first.
pub fn renamed(addressed: Place, book: BookId, at: u32) -> Option<Place> {
    let (named, page) = match addressed {
        Place::Read { book } => (book, 0),
        Place::Page { book, page } | Place::Passage { book, page, .. } => (book, page),
        _ => return None,
    };
    (named == book && page != at).then_some(Place::Page { book, page: at })
}
