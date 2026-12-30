use dioxus::prelude::*;

use crate::screens::page::reader::Reader;

/// Says the picked words to those who hear the screen.
#[component]
pub(crate) fn Heard() -> Element {
    let reader = use_context::<Reader>();
    let words = picked(reader).unwrap_or_default();
    rsx! {
        p { id: "picked-words", class: "unseen", role: "status", "{words}" }
    }
}

fn picked(reader: Reader) -> Option<String> {
    let (page, picking) = (reader.picked)()?;
    let chosen = picking.settled()?;
    let held = reader.held.read();
    let view = &held.get(&page)?.as_ref().ok()?.view;
    let range = chosen.range(view)?;
    let start = usize::try_from(range.start()).ok()?;
    let length = usize::try_from(range.end()).ok()?.checked_sub(start)?;
    Some(view.text.chars().skip(start).take(length).collect())
}
