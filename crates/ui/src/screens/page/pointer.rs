use std::rc::Rc;

use dioxus::prelude::*;
use web_sys::Element as Node;

use crate::page_size::text_scroll;
use crate::picking::Picking;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::reader::Reader;
use crate::screens::page::timer::{Timer, use_timer};
use crate::selection::Point;

/// How long a finger rests before it picks.
const LONG_PRESS: i32 = 450;

/// What a pointer on one page does to the chosen words.
#[derive(Clone)]
pub(crate) struct Pointer {
    loaded: Rc<Loaded>,
    page: u32,
    reader: Reader,
    /// The pointer that is down now.
    finger: Signal<Picking>,
    timer: Timer,
    held: Callback<()>,
}

pub(crate) fn use_pointer(reader: Reader, page: u32, loaded: Rc<Loaded>) -> Pointer {
    let finger = use_signal(Picking::default);
    let timer = use_timer();
    let shown = Rc::clone(&loaded);
    let held = use_callback(move |()| {
        let next = finger.peek().held(&shown.view);
        choose(reader, page, finger, next);
    });
    Pointer {
        loaded,
        page,
        reader,
        finger,
        timer,
        held,
    }
}

impl Pointer {
    /// The sheet keeps the pointer, also over a mark that goes away under it.
    pub(crate) fn down(&self, event: &PointerEvent) {
        let (Some(sheet), Some(at)) = (sheet(self.page), self.place(event)) else {
            return;
        };
        drop(sheet.set_pointer_capture(event.pointer_id()));
        let touch = event.pointer_type() == "touch";
        let chosen = *self.reader.picked.peek();
        let chosen = chosen.filter(|(page, _)| *page == self.page);
        let before = chosen.map_or_else(Picking::default, |(_, picking)| picking);
        let next = before.press(&self.loaded.view, at, touch);
        choose(self.reader, self.page, self.finger, next);
        if touch {
            self.wait();
        }
    }

    pub(crate) fn moved(&self, event: &PointerEvent) {
        if let Some(at) = self.place(event) {
            let next = self.finger.peek().over(&self.loaded.view, at);
            choose(self.reader, self.page, self.finger, next);
        }
    }

    /// A tap that picks nothing lets go of the words, wherever they are.
    pub(crate) fn up(&self, event: &PointerEvent) {
        self.timer.stop();
        let Some(at) = self.place(event) else {
            return;
        };
        let before = *self.finger.peek();
        let next = before.release(&self.loaded.view, at);
        let mut picked = self.reader.picked;
        if before.tapping() && next.selection().is_none() {
            picked.set(None);
        }
        choose(self.reader, self.page, self.finger, next);
    }

    /// The browser took the pointer, to scroll.
    pub(crate) fn cancel(&self) {
        self.timer.stop();
        let mut finger = self.finger;
        let next = finger.peek().cancel();
        finger.set(next);
    }

    /// A finger that picks must not scroll with it.
    pub(crate) fn swiped(&self, event: &TouchEvent) {
        if self.finger.peek().dragging() {
            event.prevent_default();
        }
    }

    fn wait(&self) {
        let held = self.held;
        self.timer.set(LONG_PRESS, move || held.call(()));
    }

    /// Where the pointer is, in parts of the page from its top left.
    fn place(&self, event: &PointerEvent) -> Option<Point> {
        let area = sheet(self.page)?.get_bounding_client_rect();
        let client = event.client_coordinates();
        Some(Point {
            x: (client.x - area.left()) / area.width(),
            y: (client.y - area.top()) / area.height(),
        })
    }
}

/// Keeps what the finger did, and shows the words it chose.
fn choose(reader: Reader, page: u32, mut finger: Signal<Picking>, next: Picking) {
    let before = *finger.peek();
    if before.dragging() || next.dragging() {
        let mut picked = reader.picked;
        let chosen = next.selection().map(|_| (page, next));
        if *picked.peek() != chosen {
            picked.set(chosen);
        }
    }
    if before != next {
        finger.set(next);
    }
}

/// Scrolls pages that are wider than the screen to where this one's text starts.
pub(crate) fn scroll_to_text(page: u32, loaded: &Loaded) {
    let (Some(scroll), Some(sheet)) = (node("strip-scroll"), sheet(page)) else {
        return;
    };
    if scroll.scroll_left() == 0 {
        let width = sheet.get_bounding_client_rect().width();
        scroll.set_scroll_left(text_scroll(&loaded.view, width) as i32);
    }
}

fn sheet(page: u32) -> Option<Node> {
    node(&format!("sheet-{page}"))
}

fn node(id: &str) -> Option<Node> {
    web_sys::window()?.document()?.get_element_by_id(id)
}
