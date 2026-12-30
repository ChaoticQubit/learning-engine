use std::rc::Rc;

use contract::{BookId, PageIndex};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;
use crate::page_size::picture_side;
use crate::reading::needed::next_to_load;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::reader::Reader;
use crate::screens::page::sight::Sight;

/// Loads the wanted pages one at a time, so that the program never draws pages
/// that were scrolled past while others waited, and lets the rest go. A page whose
/// picture became too small while it loaded is asked for again.
pub(crate) fn use_loader(mut reader: Reader) {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut busy = use_signal(|| false);
    let fill = use_callback(move |()| {
        if *busy.peek() {
            return;
        }
        busy.set(true);
        let backend = Rc::clone(&backend);
        spawn(async move {
            while let Some(page) = next(&mut reader) {
                let side = side(&reader, page);
                let loaded = load(&*backend, reader.book, page, side).await;
                keep(reader, page, loaded);
            }
            busy.set(false);
        });
    });
    use_effect(move || {
        reader.wanted.read();
        fill.call(());
    });
}

/// Keeps a loaded page, unless its picture became too small on the way.
fn keep(mut reader: Reader, page: u32, loaded: Result<Rc<Loaded>, BackendError>) {
    let small = |held: &Rc<Loaded>| blurred(&reader, page, held);
    if !loaded.as_ref().is_ok_and(small) {
        reader.held.write().insert(page, loaded);
    }
}

fn next(reader: &mut Reader) -> Option<u32> {
    let wanted = reader.wanted.peek().clone();
    let gone = |page: &u32| !wanted.contains(page);
    if reader.held.peek().keys().any(gone) {
        reader.held.write().retain(|page, _| wanted.contains(page));
    }
    let held = reader.held.peek();
    next_to_load(&wanted, |page| held.contains_key(&page))
}

/// Lets the pages go whose picture is too small for how wide pages are now.
pub(crate) fn drop_blurred(mut reader: Reader) {
    let sharp = |page: &u32, found: &Result<Rc<Loaded>, BackendError>| {
        found
            .as_ref()
            .is_ok_and(|held| !blurred(&reader, *page, held))
    };
    let held = reader.held.peek().clone();
    let dropped: Vec<u32> = held
        .iter()
        .filter(|(p, f)| !sharp(p, f))
        .map(|(p, _)| *p)
        .collect();
    if dropped.is_empty() {
        return;
    }
    reader
        .held
        .write()
        .retain(|page, _| !dropped.contains(page));
    reader.wanted.write();
}

/// Whether the pages have grown since this picture was asked for.
fn blurred(reader: &Reader, page: u32, held: &Loaded) -> bool {
    held.side < side(reader, page)
}

/// The picture side that is sharp for `page` as wide as pages are now.
fn side(reader: &Reader, page: u32) -> u32 {
    let width = Sight::now().map_or(704.0, |sight| sight.width);
    let ratio = web_sys::window().map_or(1.0, |window| window.device_pixel_ratio());
    picture_side(width, ratio, reader.column.peek().ratio(page))
}

pub(crate) async fn load(
    backend: &dyn Backend,
    book: BookId,
    page: u32,
    side: u32,
) -> Result<Rc<Loaded>, BackendError> {
    let index = PageIndex::new(page);
    let view = backend.page(book, index).await?;
    let picture = backend.picture(book, index, side).await?;
    Ok(Rc::new(Loaded {
        view,
        picture,
        side,
    }))
}
