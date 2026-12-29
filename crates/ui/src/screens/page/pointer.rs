use std::rc::Rc;

use contract::PageView;
use dioxus::prelude::*;
use web_sys::Element as Node;

use crate::page_size::text_scroll;
use crate::picking::Picking;
use crate::screens::page::leaf::Loaded;
use crate::selection::Point;

/// What a pointer on the sheet does to the chosen words.
#[derive(Clone)]
pub(crate) struct Pointer {
    loaded: Rc<Loaded>,
    picking: Signal<Picking>,
}

impl Pointer {
    pub(crate) fn new(loaded: Rc<Loaded>, picking: Signal<Picking>) -> Self {
        Self { loaded, picking }
    }

    /// The sheet keeps the pointer, also over a mark that goes away under it.
    pub(crate) fn down(&self, event: &PointerEvent) {
        let (Some(sheet), Some(at)) = (node("sheet"), place(event)) else {
            return;
        };
        drop(sheet.set_pointer_capture(event.pointer_id()));
        let touch = event.pointer_type() == "touch";
        self.set((self.picking)().press(&self.loaded.view, at, touch));
    }

    pub(crate) fn moved(&self, event: &PointerEvent) {
        if let Some(at) = place(event).filter(|_| (self.picking)().dragging()) {
            self.set((self.picking)().over(&self.loaded.view, at));
        }
    }

    pub(crate) fn up(&self, event: &PointerEvent) {
        if let Some(at) = place(event) {
            self.set((self.picking)().release(&self.loaded.view, at));
        }
    }

    fn set(&self, next: Picking) {
        let mut picking = self.picking;
        if next != picking() {
            picking.set(next);
        }
    }
}

/// Scrolls a page that is wider than the screen to where its text starts.
pub(crate) fn scroll_to_text(view: &PageView) {
    let (Some(scroll), Some(sheet)) = (node("sheet-scroll"), node("sheet")) else {
        return;
    };
    let width = sheet.get_bounding_client_rect().width();
    scroll.set_scroll_left(text_scroll(view, width) as i32);
}

fn node(id: &str) -> Option<Node> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

/// Where the pointer is, in parts of the page from its top left.
fn place(event: &PointerEvent) -> Option<Point> {
    let area = node("sheet")?.get_bounding_client_rect();
    let client = event.client_coordinates();
    Some(Point {
        x: (client.x - area.left()) / area.width(),
        y: (client.y - area.top()) / area.height(),
    })
}
