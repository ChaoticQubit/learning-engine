use std::collections::HashSet;

use gateway_pdf::{MOST_ENTRIES, MOST_LEVELS, Outline, OutlineEntry, PdfError};
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::object::{Dict, MaybeRef, ObjRef, String as PdfString};

use crate::destination::Destinations;
use crate::title::title;

/// An outline item still to be read. `depth` is where it is in the file, and
/// `level` how many of the entries given stand above it.
struct Waiting<'a> {
    item: MaybeRef<Dict<'a>>,
    depth: u8,
    level: u8,
}

/// The table of contents of the file. At most [`MOST_ENTRIES`] items are read,
/// those that are left out counted.
pub(crate) fn outline(pdf: &Pdf) -> Result<Outline, PdfError> {
    let catalog = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id());
    let catalog = catalog.unwrap_or_default();
    let top = catalog.get::<Dict<'_>>(b"Outlines").unwrap_or_default();
    let mut waiting = Vec::new();
    waiting.extend(top.get_raw(b"First").map(|item| Waiting {
        item,
        depth: 0,
        level: 0,
    }));
    Outline::new(walk(pdf, &catalog, waiting)).map_err(|_| PdfError::Failed)
}

/// Reads the items in reading order, without recursion and each only once.
fn walk<'a>(pdf: &'a Pdf, catalog: &Dict<'a>, mut waiting: Vec<Waiting<'a>>) -> Vec<OutlineEntry> {
    let destinations = Destinations::new(pdf, catalog);
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    let mut read = 0;
    while read < MOST_ENTRIES
        && let Some(next) = waiting.pop()
    {
        let Some(item) = opened(pdf, next.item, &mut seen) else {
            continue;
        };
        read += 1;
        let made = entry(&destinations, &item, next.level);
        let level = next.level + u8::from(made.is_some());
        let after = item.get_raw(b"Next").map(|item| Waiting { item, ..next });
        waiting.extend(after);
        let depth = next.depth + 1;
        let first = item.get_raw(b"First").filter(|_| depth < MOST_LEVELS);
        waiting.extend(first.map(|item| Waiting { item, depth, level }));
        entries.extend(made);
    }
    entries
}

/// The dictionary of an item, unless it was read before.
fn opened<'a>(
    pdf: &'a Pdf,
    item: MaybeRef<Dict<'a>>,
    seen: &mut HashSet<ObjRef>,
) -> Option<Dict<'a>> {
    match item {
        MaybeRef::NotRef(item) => Some(item),
        MaybeRef::Ref(at) if seen.insert(at) => pdf.xref().get(at.into()),
        MaybeRef::Ref(_) => None,
    }
}

/// `None` for an item without a title or without a page.
fn entry<'a>(destinations: &Destinations<'a>, item: &Dict<'a>, level: u8) -> Option<OutlineEntry> {
    let title = title(&item.get::<PdfString<'a>>(b"Title")?);
    let (page, spot) = destinations.of(item)?;
    OutlineEntry::new(title, level, page, spot).ok()
}
