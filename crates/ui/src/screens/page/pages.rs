use std::rc::Rc;

use dioxus::prelude::*;

use crate::page_name::page_name;
use crate::screens::page::heard::Heard;
use crate::screens::page::keys::Keys;
use crate::screens::page::reader::Reader;
use crate::screens::page::sight::{GAP, STRIP};
use crate::screens::page::slot::Slot;

const HELP: &str = "Pages of the book. Left and right arrows move by a word, Shift and \
    arrows pick more or less, Escape lets go, Enter opens what to do with them.";

/// All pages under each other. Only those near the window are in the document,
/// and room is left for the others.
#[component]
pub(crate) fn Pages(labels: Rc<[Option<String>]>, title: String) -> Element {
    let reader = use_context::<Reader>();
    let column = (reader.column)();
    let count = column.count();
    let (top, bottom) = (reader.seen)();
    let first = top.saturating_sub(1);
    let end = bottom.saturating_add(2).min(count);
    let before = room(column.above(first), first);
    let after = room(column.above(count) - column.above(end), count - end);
    let held = reader.held.read();
    let keys = Keys::new(reader);
    rsx! {
        Heard {}
        div { id: "strip-scroll", class: "column-scroll",
            div {
                id: STRIP,
                class: "column",
                tabindex: "0",
                role: "group",
                aria_label: HELP,
                onkeydown: move |event| keys.pressed(&event),
                div { padding_top: before }
                for page in first..end {
                    Slot {
                        key: "{page}",
                        page,
                        shape: "1 / {column.ratio(page)}",
                        label: "{page_name(page, &labels)}, {title}",
                        held: held.get(&page).cloned(),
                    }
                }
                div { padding_top: after }
            }
        }
    }
}

/// The height of `pages` pages that are `shape` widths high in all.
fn room(shape: f64, pages: u32) -> String {
    let gaps = f64::from(pages) * GAP;
    format!("calc({}% + {gaps}px)", shape * 100.0)
}
