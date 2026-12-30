use contract::BookId;
use web_sys::Storage;

use crate::reading::kept::Kept;

/// Where the learner stopped in this book, as this browser keeps it.
pub(crate) fn left(book: BookId) -> Option<Kept> {
    let kept = storage()?.get_item(&name(book)).ok()??;
    Kept::parse(&kept)
}

pub(crate) fn keep(book: BookId, kept: Kept) {
    if let Some(storage) = storage() {
        drop(storage.set_item(&name(book), &kept.written()));
    }
}

fn name(book: BookId) -> String {
    format!("left.{}", book.uuid())
}

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok()?
}
