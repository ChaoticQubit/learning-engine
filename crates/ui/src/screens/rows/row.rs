use dioxus::prelude::*;

use crate::book::choice::Tick;
use crate::screens::icon::{Icon, Picture};
use crate::screens::rows::walk::walk;

/// What one row of a tree says.
#[derive(Clone, PartialEq)]
pub(crate) struct Said {
    pub(crate) depth: u8,
    pub(crate) title: String,
    pub(crate) note: String,
    /// Nothing below it can be practised.
    pub(crate) quiet: bool,
    /// Whether it is open, when it can be opened.
    pub(crate) open: Option<bool>,
}

/// A row of a tree. With a `tick` pressing it ticks, and a button beside it
/// opens it; with a `href` it goes there; else pressing it opens it.
#[component]
pub(crate) fn Row(
    said: Said,
    tick: Option<Tick>,
    href: Option<String>,
    press: EventHandler<()>,
    flip: EventHandler<()>,
) -> Element {
    let (depth, open) = (said.depth, said.open);
    let quiet = if said.quiet { "quiet-node" } else { "" };
    rsx! {
        li {
            class: "node depth-{depth.min(4)} {quiet}",
            onkeydown: move |event| walk(&event, open, flip),
            if let Some(href) = href {
                a { class: "button node-main", "data-row": "{depth}", href, Words { said: said.clone() } }
            } else if let Some(tick) = tick {
                TickRow { said: said.clone(), tick, press, flip }
            } else {
                button {
                    class: "node-main",
                    r#type: "button",
                    "data-row": "{depth}",
                    aria_expanded: open.map(|open| if open { "true" } else { "false" }),
                    onclick: move |_| press.call(()),
                    Words { said: said.clone() }
                    Icon { picture: Picture::On }
                }
            }
            if let Some(open) = open.filter(|_| tick.is_some()) {
                Flip { title: said.title.clone(), open, flip }
            }
        }
    }
}

#[component]
fn TickRow(said: Said, tick: Tick, press: EventHandler<()>, flip: EventHandler<()>) -> Element {
    let checked = match tick {
        Tick::On => "true",
        Tick::Partly => "mixed",
        Tick::Off => "false",
    };
    let (quiet, depth) = (said.quiet, said.depth);
    rsx! {
        button {
            class: "node-main",
            r#type: "button",
            role: "checkbox",
            "data-row": "{depth}",
            aria_checked: checked,
            aria_disabled: (quiet && tick == Tick::Off).then_some("true"),
            onclick: move |_| press.call(()),
            onkeydown: move |event| {
                if event.key() == Key::Enter {
                    event.prevent_default();
                    flip.call(());
                }
            },
            span { class: "box", aria_hidden: "true" }
            Words { said }
        }
    }
}

#[component]
fn Words(said: Said) -> Element {
    rsx! {
        span { class: "node-words",
            span { class: "node-title", "{said.title}" }
            span { class: "node-note", "{said.note}" }
        }
    }
}

#[component]
fn Flip(title: String, open: bool, flip: EventHandler<()>) -> Element {
    let label = if open { "Close" } else { "Open" };
    rsx! {
        button {
            class: "node-flip",
            r#type: "button",
            aria_label: "{label} {title}",
            aria_expanded: if open { "true" } else { "false" },
            onclick: move |_| flip.call(()),
            Icon { picture: Picture::On }
        }
    }
}
