use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element as Node, HtmlElement};

use crate::book::tree_move::{TreeMove, row_above, tree_move};

/// Moves through the tree, or opens and closes a row, as the key asks.
pub(crate) fn walk(event: &KeyboardEvent, open: Option<bool>, flip: EventHandler<()>) {
    let key = event.key().to_string();
    let Some(asked) = tree_move(&key, open.is_some(), open == Some(true)) else {
        return;
    };
    event.prevent_default();
    match asked {
        TreeMove::Toggle => flip.call(()),
        other => focus(other),
    }
}

fn focus(asked: TreeMove) {
    let rows = rows();
    let Some(here) = current(&rows) else {
        return;
    };
    let to = match asked {
        TreeMove::Previous => here.checked_sub(1),
        TreeMove::Next => Some(here + 1),
        TreeMove::Parent => row_above(&rows.iter().map(depth).collect::<Vec<_>>(), here),
        TreeMove::Toggle => None,
    };
    if let Some(row) = to.and_then(|to| rows.get(to)) {
        drop(row.focus());
    }
}

fn depth(row: &HtmlElement) -> u8 {
    let depth = row.get_attribute("data-row");
    depth.and_then(|depth| depth.parse().ok()).unwrap_or(0)
}

/// The row the focus is in, also when it is on the button that opens it.
fn current(rows: &[HtmlElement]) -> Option<usize> {
    let active: Node = web_sys::window()?.document()?.active_element()?;
    let item = active.closest("li").ok()??;
    let row = item.query_selector("[data-row]").ok()??;
    rows.iter().position(|one| one.is_same_node(Some(&row)))
}

fn rows() -> Vec<HtmlElement> {
    let document = web_sys::window().and_then(|window| window.document());
    let found = document.and_then(|document| document.query_selector_all("main [data-row]").ok());
    let Some(found) = found else {
        return Vec::new();
    };
    let nodes = (0..found.length()).filter_map(|at| found.item(at));
    nodes.filter_map(|node| node.dyn_into().ok()).collect()
}
