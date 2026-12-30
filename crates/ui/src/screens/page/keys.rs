use contract::PageView;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::page_key::{PageKey, page_key};
use crate::picking::Picking;
use crate::screens::page::reader::Reader;
use crate::screens::page::sight::{STRIP, Sight};
use crate::selection::Step;

/// What the keys do on the pages.
#[derive(Clone, Copy)]
pub(crate) struct Keys {
    reader: Reader,
}

impl Keys {
    pub(crate) fn new(reader: Reader) -> Self {
        Self { reader }
    }

    pub(crate) fn pressed(self, event: &KeyboardEvent) {
        let held = event.modifiers();
        if held.ctrl() || held.alt() || held.meta() {
            return;
        }
        let Some(key) = page_key(&event.key().to_string(), held.shift()) else {
            return;
        };
        let mut picked = self.reader.picked;
        match key {
            PageKey::Word(step) => self.step(step),
            PageKey::Clear => {
                picked.set(None);
                focus(&format!("#{STRIP}"));
            }
            PageKey::Take if on_the_pages(event) => focus("#word-bar button"),
            PageKey::Take => return,
        }
        event.prevent_default();
    }

    /// Moves or lengthens the picked words, or picks the first one in sight
    /// when there are none or their page was left far behind.
    fn step(self, step: Step) {
        let mut picked = self.reader.picked;
        let chosen = *picked.peek();
        let next = chosen
            .and_then(|(page, picking)| self.view(page, |view| (page, picking.step(view, step))));
        if let Some((page, picking)) = next.or_else(|| self.first_in_sight()) {
            picked.set(Some((page, picking)));
            reveal(page, picking, self);
        }
    }

    fn first_in_sight(self) -> Option<(u32, Picking)> {
        let sight = Sight::now()?;
        let spot = sight.spot(&self.reader.column.peek(), sight.line());
        let below = self.view(spot.page, |view| {
            let under = view
                .words
                .iter()
                .position(|word| word.place.top() >= spot.down);
            under.map(|index| (spot.page, Picking::at(view, index)))
        });
        let at = *self.reader.at.peek();
        below
            .flatten()
            .or_else(|| self.view(at, |view| (at, Picking::at(view, 0))))
    }

    fn view<T>(self, page: u32, read: impl FnOnce(&PageView) -> T) -> Option<T> {
        let loaded = self.reader.loaded(page)?;
        Some(read(&loaded.view))
    }
}

/// `Enter` on a button of the word bar presses it.
fn on_the_pages(event: &KeyboardEvent) -> bool {
    let document = web_sys::window().and_then(|window| window.document());
    let focused = document.and_then(|document| document.active_element());
    event.key() == Key::Enter && focused.is_some_and(|it| it.id() == STRIP)
}

fn focus(selector: &str) {
    let document = web_sys::window().and_then(|window| window.document());
    let found = document.and_then(|document| document.query_selector(selector).ok().flatten());
    if let Some(Ok(node)) = found.map(JsCast::dyn_into::<HtmlElement>) {
        drop(node.focus());
    }
}

/// Scrolls a picked word that is out of sight into the upper third.
fn reveal(page: u32, picking: Picking, keys: Keys) {
    let start = keys.view(page, |view| picking.selection()?.start(view));
    let (Some(Some(start)), Some(sight)) = (start, Sight::now()) else {
        return;
    };
    let column = keys.reader.column.peek().clone();
    let top = sight.spot(&column, sight.bar);
    let bottom = sight.spot(&column, sight.height);
    let word = (page, start.y);
    let outside = word < (top.page, top.down) || word > (bottom.page, bottom.down - 0.05);
    if outside {
        let spot = crate::reading::column::Position {
            page,
            down: start.y,
        };
        sight.show(&column, spot, sight.height / 3.0);
    }
}
