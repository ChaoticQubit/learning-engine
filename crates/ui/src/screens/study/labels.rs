use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::backend::Backend;

/// The labels of the pages of a book, `None` until they are there. Without an
/// answer every page is called by its sheet, which is still true.
pub(crate) fn use_labels(book: Option<BookId>) -> Option<Vec<Option<String>>> {
    let backend = use_context::<Rc<dyn Backend>>();
    let labels = use_resource(move || {
        let backend = Rc::clone(&backend);
        async move {
            match book {
                Some(book) => backend.labels(book).await.unwrap_or_default(),
                None => Vec::new(),
            }
        }
    });
    labels()
}
