use std::collections::HashMap;

use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Dict, MaybeRef, Object};

use crate::pdf_tree::pairs;

/// The most names taken from a name tree.
const MOST_NAMES: usize = 200_000;

pub(crate) type Names<'a> = HashMap<Vec<u8>, MaybeRef<Object<'a>>>;

/// The names of the tree under `root` with their values. Only names written in
/// a list itself count, so that one long string cannot be copied over and over.
pub(crate) fn names<'a>(pdf: &'a Pdf, root: Dict<'a>) -> Names<'a> {
    let mut names = Names::new();
    pairs(pdf, root, b"Names", MOST_NAMES, |name, value| {
        if let MaybeRef::NotRef(Object::String(name)) = name {
            names.entry(name.to_vec()).or_insert(value);
        }
    });
    names
}
