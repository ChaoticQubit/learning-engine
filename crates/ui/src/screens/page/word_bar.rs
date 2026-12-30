use std::rc::Rc;

use contract::Rect;
use dioxus::prelude::*;

use crate::screens::page::leaf::Loaded;
use crate::screens::page::reader::{Asked, Reader};

/// What can be done with the picked words, at the words.
#[component]
pub(crate) fn WordBar(page: u32, loaded: Rc<Loaded>) -> Element {
    let reader = use_context::<Reader>();
    let shown = Rc::clone(&loaded);
    let ask = use_callback(move |write: bool| ask(reader, page, Rc::clone(&shown), write));
    let picked = (reader.picked)().filter(|(on, _)| *on == page);
    let chosen = picked.and_then(|(_, picking)| picking.settled());
    let Some(chosen) = chosen else {
        return rsx! {};
    };
    let words = loaded.view.words.iter().enumerate();
    let mut words = words.filter_map(|(index, word)| chosen.contains(index).then_some(word.place));
    let Some(first) = words.next() else {
        return rsx! {};
    };
    let last = words.next_back().unwrap_or(first);
    rsx! {
        div {
            id: "word-bar",
            class: "word-bar",
            role: "group",
            aria_label: "The picked words",
            left: across(first, last),
            top: under(last),
            bottom: over(first, last),
            onpointerdown: move |event| event.stop_propagation(),
            onpointerup: move |event| event.stop_propagation(),
            button { r#type: "button", onclick: move |_| ask.call(false), "Make questions" }
            button { r#type: "button", onclick: move |_| ask.call(true), "Write one" }
        }
    }
}

/// Asks for questions about the picked words, or about all of the page `at`
/// when there are none, or none on a page that is still loaded.
pub(crate) fn ask_here(reader: Reader, at: u32) {
    let picked = *reader.picked.peek();
    let here = |page| reader.loaded(page).is_some();
    let on = picked.filter(|(on, picking)| picking.settled().is_some() && here(*on));
    let page = on.map_or(at, |(page, _)| page);
    if let Some(loaded) = reader.loaded(page) {
        ask(reader, page, loaded, false);
    }
}

/// Asks the panel for questions about the picked words of `page`, and lets
/// them go, so that the bar does not stand over the next ones.
fn ask(reader: Reader, page: u32, loaded: Rc<Loaded>, write: bool) {
    let picking = reader.picked.peek().filter(|(on, _)| *on == page);
    let chosen = picking.and_then(|(_, picking)| picking.selection());
    let range = chosen.and_then(|chosen| chosen.range(&loaded.view));
    let mut picked = reader.picked;
    picked.set(None);
    reader.ask(Asked {
        page,
        range,
        write,
        turn: 0,
        loaded,
    });
}

fn across(first: Rect, last: Rect) -> String {
    let left = first.left().min(last.left()) * 100.0;
    format!("min({left}%, calc(100% - 17rem))")
}

/// The bar stands under the last word, or over the first where the page ends
/// soon.
fn under(last: Rect) -> String {
    match last.bottom() < 0.9 {
        true => format!("calc({}% + 0.5rem)", last.bottom() * 100.0),
        false => "auto".to_owned(),
    }
}

fn over(first: Rect, last: Rect) -> String {
    match last.bottom() < 0.9 {
        true => "auto".to_owned(),
        false => format!("calc({}% + 0.5rem)", (1.0 - first.top()) * 100.0),
    }
}
