use std::collections::HashSet;

use gateway_pdf::PdfError;
use hayro::hayro_syntax::object::{Array, Dict, Name, Object};
use hayro::hayro_syntax::page::Page;

/// The most pixels one picture may say it has.
const MOST_PIXELS: u64 = 100_000_000;

/// The most lists and dictionaries that are looked through behind one page.
const MOST_LOOKS: usize = 1_000_000;

/// Refuses a page on which a picture says it has more than [`MOST_PIXELS`],
/// or more behind it than is looked through. The dictionaries alone are read,
/// so a picture written into a content stream is not seen.
pub(crate) fn refuse_large_pictures(page: &Page<'_>) -> Result<(), PdfError> {
    let mut ahead = roots(page);
    let mut seen = HashSet::new();
    let mut looks = 0;
    while let Some(object) = ahead.pop() {
        match object {
            Object::Stream(stream) => ahead.push(Object::Dict(stream.dict().clone())),
            Object::Array(array) if seen.insert(array.data().as_ptr()) => {
                looks += 1;
                ahead.extend(array.iter::<Object<'_>>().filter(holds_more));
            }
            Object::Dict(dict) if seen.insert(dict.data().as_ptr()) => {
                looks += 1;
                if says_too_many(&dict) {
                    return Err(PdfError::TooLarge);
                }
                let values = dict.keys().filter_map(|key| dict.get::<Object<'_>>(&key));
                ahead.extend(values.filter(holds_more));
            }
            _ => {}
        }
        if looks > MOST_LOOKS {
            return Err(PdfError::TooLarge);
        }
    }
    Ok(())
}

/// What drawing the page starts from: its resources, and how the notes on it
/// look. A note also points back at its page, which is not followed.
fn roots<'a>(page: &Page<'a>) -> Vec<Object<'a>> {
    let resources = page.resources();
    let named = [
        &resources.x_objects,
        &resources.patterns,
        &resources.ext_g_states,
        &resources.fonts,
    ];
    let notes = page.raw().get::<Array<'a>>(b"Annots");
    let looks = notes.iter().flat_map(|notes| notes.iter::<Dict<'a>>());
    let looks = looks.filter_map(|note| note.get::<Object<'a>>(b"AP"));
    let named = named.into_iter().map(|named| Object::Dict(named.clone()));
    named.chain(looks).collect()
}

fn holds_more(value: &Object<'_>) -> bool {
    matches!(
        value,
        Object::Dict(_) | Object::Array(_) | Object::Stream(_)
    )
}

/// Read as the library reads the sides of a picture.
fn says_too_many(dict: &Dict<'_>) -> bool {
    let is_picture = dict
        .get::<Name<'_>>(b"Subtype")
        .is_some_and(|kind| kind.as_ref() == b"Image");
    let side = |short: &[u8], long: &[u8]| {
        let side = dict.get::<u32>(short).or_else(|| dict.get::<u32>(long));
        side.map_or(0, u64::from)
    };
    is_picture && side(b"W", b"Width") * side(b"H", b"Height") > MOST_PIXELS
}
