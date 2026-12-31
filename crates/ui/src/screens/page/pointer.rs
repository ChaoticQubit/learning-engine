use std::rc::Rc;

use dioxus::prelude::*;
use web_sys::Element as Node;

use crate::picking::{Picking, Reach};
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
        if let Some(reach) = reach(page) {
            let next = finger.peek().held(&shown.view, reach);
            choose(reader, page, finger, next);
        }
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
    /// A second finger comes to enlarge the page, so it ends the first one's
    /// wait to pick.
    pub(crate) fn down(&self, event: &PointerEvent) {
        if !event.is_primary() {
            self.cancel();
            return;
        }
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

    /// A tap picks a word, or lets go of the words, wherever they are.
    pub(crate) fn up(&self, event: &PointerEvent) {
        self.timer.stop();
        let (Some(at), Some(reach)) = (self.place(event), reach(self.page)) else {
            return;
        };
        let before = *self.finger.peek();
        let next = before.release(&self.loaded.view, at, reach);
        if before.tapping() {
            let mut picked = self.reader.picked;
            picked.set(next.selection().map(|_| (self.page, next)));
        }
        choose(self.reader, self.page, self.finger, next);
    }

    /// The pointer no longer picks: the browser took it, or a finger joined it.
    pub(crate) fn cancel(&self) {
        self.timer.stop();
        let next = self.finger.peek().cancel();
        choose(self.reader, self.page, self.finger, next);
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

fn reach(page: u32) -> Option<Reach> {
    let area = sheet(page)?.get_bounding_client_rect();
    Some(Reach::on(area.width(), area.height()))
}

fn sheet(page: u32) -> Option<Node> {
    let id = format!("sheet-{page}");
    web_sys::window()?.document()?.get_element_by_id(&id)
}
