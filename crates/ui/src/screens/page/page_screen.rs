use std::rc::Rc;

use contract::{BookId, PageIndex, QuestionId};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::page_name::page_name;
use crate::page_size::picture_side;
use crate::place::Place;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::page::go_to::PageTurner;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::sheet::Sheet;
use crate::screens::page::sought::Sought;
use crate::screens::page::turning::KeyTurn;

/// Screens narrower than this show a page at twice their width, so that a
/// word is big enough for a finger.
const NARROW: f64 = 640.0;
const WIDEST: f64 = 704.0;
/// How much longer than wide a page usually is.
const TALL: f64 = 1.4;

/// A book opened at one page. The way to other pages stays while they load.
#[component]
pub(crate) fn PageScreen(book: BookId, page: u32, question: Option<QuestionId>) -> Element {
    use_context_provider(|| KeyTurn(Signal::new(false)));
    let mut sought = use_context_provider(|| Sought(Signal::new(question)));
    if *sought.0.peek() != question {
        sought.0.set(question);
    }
    let view = use_load("the book", move |backend| async move {
        let view = backend.book(book).await?;
        let labels: Rc<[Option<String>]> = backend.labels(book).await?.into();
        Ok((view, labels))
    });
    let (view, labels) = match view {
        Ok((found, _)) => found,
        Err(shown) => return shown,
    };
    rsx! {
        Heading { text: view.book.title.clone() }
        a { href: Place::Questions { book }.address(), "Questions of this book" }
        PageTurner { book, page, labels: Rc::clone(&labels) }
        for page in [page] {
            Leaf {
                key: "{page}",
                book,
                page,
                count: view.pages,
                label: "{page_name(page, &labels)}, {view.book.title}",
            }
        }
    }
}

/// The picture of one page. The next one is asked for ahead, and the browser
/// keeps it until it is shown.
#[component]
pub(crate) fn Leaf(book: BookId, page: u32, count: u32, label: String) -> Element {
    let side = use_hook(window_side);
    let loaded = use_load("the page", move |backend| async move {
        let index = PageIndex::new(page);
        let view = backend.page(book, index).await?;
        let picture = backend.picture(book, index, side).await?;
        Ok(Rc::new(Loaded { view, picture }))
    });
    use_ahead(book, page.saturating_add(1), count, side);
    match loaded {
        Ok((loaded, _)) => rsx! {
            Sheet { loaded, book, page, count, label }
        },
        Err(shown) => shown,
    }
}

/// Asks for the next page. A failure shows when the learner gets there.
fn use_ahead(book: BookId, page: u32, count: u32, side: u32) {
    let backend = use_context::<Rc<dyn Backend>>();
    use_future(move || {
        let backend = Rc::clone(&backend);
        async move {
            if page < count {
                drop(backend.picture(book, PageIndex::new(page), side).await);
            }
        }
    });
}

fn window_side() -> u32 {
    let window = web_sys::window();
    let width = window.as_ref().and_then(|window| window.inner_width().ok());
    let width = width.and_then(|width| width.as_f64()).unwrap_or(1280.0);
    let ratio = window.map_or(1.0, |window| window.device_pixel_ratio());
    let shown = if width < NARROW {
        width * 2.0
    } else {
        width.min(WIDEST)
    };
    picture_side(shown, ratio, TALL)
}
