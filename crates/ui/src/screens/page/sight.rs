use web_sys::{DomRect, Window};

use crate::reading::column::{Column, Position};

pub(crate) const STRIP: &str = "strip";
pub(crate) const BAR: &str = "reader-bar";
/// The space under each page, in points, as `page.css` has it.
pub(crate) const GAP: f64 = 16.0;

/// How the pages stand in the window.
#[derive(Clone, Copy)]
pub(crate) struct Sight {
    /// Where the first page begins, from the top of the window.
    top: f64,
    pub(crate) width: f64,
    /// The height of the bar that stays at the top.
    pub(crate) bar: f64,
    pub(crate) height: f64,
}

impl Sight {
    pub(crate) fn now() -> Option<Self> {
        let window = web_sys::window()?;
        let pages = area(&window, STRIP)?;
        Some(Self {
            top: pages.top(),
            width: pages.width(),
            bar: area(&window, BAR).map_or(0.0, |bar| bar.height()),
            height: window.inner_height().ok()?.as_f64()?,
        })
    }

    /// Where the top of what is read stands: just under the bar.
    pub(crate) fn line(&self) -> f64 {
        self.bar + 1.0
    }

    /// The place in the book `line` points under the top of the window.
    pub(crate) fn spot(&self, column: &Column, line: f64) -> Position {
        column.spot(line - self.top, self.width, GAP)
    }

    /// Scrolls until `spot` stands `line` points under the top of the window.
    pub(crate) fn show(&self, column: &Column, spot: Position, line: f64) {
        let by = self.top + column.height_of(spot, self.width, GAP) - line;
        if let Some(window) = web_sys::window() {
            window.scroll_by_with_x_and_y(0.0, by);
        }
    }
}

fn area(window: &Window, id: &str) -> Option<DomRect> {
    let node = window.document()?.get_element_by_id(id)?;
    Some(node.get_bounding_client_rect())
}
