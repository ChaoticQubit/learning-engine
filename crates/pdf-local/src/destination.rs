use std::cell::OnceCell;
use std::collections::HashMap;

use contract::PageIndex;
use gateway_pdf::Spot;
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Array, Dict, MaybeRef, Object, ObjectIdentifier};

use crate::name_tree::{Names, names};
use crate::shown_spot::shown_spot;

/// What the destinations of one document are looked up in.
pub(crate) struct Destinations<'a> {
    pdf: &'a Pdf,
    pages: HashMap<ObjectIdentifier, u32>,
    /// The names of a PDF 1.1 file.
    old: Dict<'a>,
    tree: Option<Dict<'a>>,
    names: OnceCell<Names<'a>>,
}

impl<'a> Destinations<'a> {
    pub(crate) fn new(pdf: &'a Pdf, catalog: &Dict<'a>) -> Self {
        let mut pages = HashMap::new();
        for (page, index) in pdf.pages().iter().zip(0..) {
            if let Some(id) = page.raw().obj_id() {
                pages.entry(id).or_insert(index);
            }
        }
        let trees = catalog.get::<Dict<'a>>(b"Names");
        Self {
            pdf,
            pages,
            old: catalog.get(b"Dests").unwrap_or_default(),
            tree: trees.and_then(|trees| trees.get(b"Dests")),
            names: OnceCell::new(),
        }
    }

    /// The page an outline entry leads to, and where on it.
    pub(crate) fn of(&self, item: &Dict<'a>) -> Option<(PageIndex, Option<Spot>)> {
        let said = item.get::<Object<'a>>(b"Dest").or_else(|| go_to(item))?;
        let written = match said {
            Object::Name(name) => explicit(self.old.get(name.as_ref())?),
            Object::String(name) => explicit(self.in_tree(&name)?),
            other => explicit(other),
        };
        self.place(&written?)
    }

    fn in_tree(&self, name: &[u8]) -> Option<Object<'a>> {
        let tree = || self.tree.clone().map(|root| names(self.pdf, root));
        let names = self.names.get_or_init(|| tree().unwrap_or_default());
        match names.get(name)? {
            MaybeRef::Ref(at) => self.pdf.xref().get((*at).into()),
            MaybeRef::NotRef(value) => Some(value.clone()),
        }
    }

    /// Reads a destination written out: the page, the kind and its numbers.
    fn place(&self, written: &Array<'a>) -> Option<(PageIndex, Option<Spot>)> {
        let mut items = written.raw_iter();
        let page = items.next()?.as_obj_ref()?;
        let index = *self.pages.get(&page.into())?;
        let page = self.pdf.pages().get(usize::try_from(index).ok()?)?;
        let kind = match items.next() {
            Some(MaybeRef::NotRef(Object::Name(kind))) => Some(kind),
            _ => None,
        };
        let mut number = || match items.next() {
            Some(MaybeRef::NotRef(Object::Number(number))) => Some(number.as_f64()),
            _ => None,
        };
        let (x, y) = match kind.as_deref() {
            Some(b"XYZ") => (number(), number()),
            Some(b"FitH" | b"FitBH") => (None, number()),
            Some(b"FitV" | b"FitBV") => (number(), None),
            Some(b"FitR") => {
                let (left, _bottom, _right) = (number(), number(), number());
                (left, number())
            }
            _ => (None, None),
        };
        Some((PageIndex::new(index), shown_spot(page, x, y)))
    }
}

/// What an action that goes to a place in this file leads to.
fn go_to<'a>(item: &Dict<'a>) -> Option<Object<'a>> {
    let action = item.get::<Dict<'a>>(b"A")?;
    let kind = action.get::<Object<'a>>(b"S")?.into_name()?;
    (kind.as_ref() == b"GoTo").then(|| action.get(b"D"))?
}

/// The destination itself, also when a name holds it in a dictionary.
fn explicit(value: Object<'_>) -> Option<Array<'_>> {
    match value {
        Object::Array(written) => Some(written),
        Object::Dict(boxed) => boxed.get(b"D"),
        _ => None,
    }
}
