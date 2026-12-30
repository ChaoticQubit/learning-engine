use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::page_key::{PageKey, page_key};
use crate::picking::Picking;
use crate::place::Place;
use crate::screens::address::go;
use crate::screens::page::leaf::Loaded;

/// Whether the last page was turned with a key on the words, so that the focus
/// goes to the words of the new one.
#[derive(Clone, Copy)]
pub(crate) struct KeyTurn(pub(crate) Signal<bool>);

/// What the keys do on the words of one page.
#[derive(Clone)]
pub(crate) struct Keys {
    loaded: Rc<Loaded>,
    at: (BookId, u32, u32),
    picking: Signal<Picking>,
    turned: KeyTurn,
}

pub(crate) fn use_keys(
    loaded: Rc<Loaded>,
    at: (BookId, u32, u32),
    picking: Signal<Picking>,
) -> Keys {
    let turned = use_context::<KeyTurn>();
    Keys {
        loaded,
        at,
        picking,
        turned,
    }
}

impl Keys {
    pub(crate) fn mounted(&self, mounted: MountedEvent) {
        let mut turned = self.turned.0;
        if turned() {
            turned.set(false);
            spawn(async move { drop(mounted.set_focus(true).await) });
        }
    }

    pub(crate) fn pressed(&self, event: &KeyboardEvent) {
        let held = event.modifiers();
        if held.ctrl() || held.alt() || held.meta() {
            return;
        }
        let pressed = event.key().to_string();
        let to = match pressed.as_str() {
            "PageUp" => Some(self.at.1.checked_sub(1)),
            "PageDown" => Some(self.at.1.checked_add(1)),
            _ => None,
        };
        if let Some(to) = to {
            event.prevent_default();
            self.turn(to);
            return;
        }
        let Some(key) = page_key(&pressed, held.shift()) else {
            return;
        };
        event.prevent_default();
        let mut picking = self.picking;
        match key {
            PageKey::Word(step) => picking.set(picking().step(&self.loaded.view, step)),
            PageKey::Clear => picking.set(Picking::default()),
            PageKey::Take => press_make(),
        }
    }

    fn turn(&self, to: Option<u32>) {
        let (book, _, count) = self.at;
        if let Some(page) = to.filter(|to| *to < count) {
            let mut turned = self.turned.0;
            turned.set(true);
            go(Place::Page { book, page });
        }
    }
}

/// `Enter` on the words does what the button beside the passage does.
fn press_make() {
    let document = web_sys::window().and_then(|window| window.document());
    let button = document.and_then(|document| document.get_element_by_id("make-question"));
    if let Some(Ok(button)) = button.map(JsCast::dyn_into::<HtmlElement>) {
        button.click();
    }
}
