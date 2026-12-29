use contract::Quote;
use dioxus::prelude::*;

use crate::questions::proposing::Round;
use crate::screens::questions::drafts::asking::{ASK, Asking};

/// The kinds, how many, and the button that asks. Looks and input only.
#[component]
pub(crate) fn WishFields(asking: Asking, quote: Quote) -> Element {
    let mut wish = asking.wish;
    let chosen = wish();
    let failed = match &asking.proposing.read().round {
        Round::Failed(why) => Some(why.clone()),
        _ => None,
    };
    rsx! {
        fieldset { class: "kinds",
            legend { "Kinds a model may propose" }
            Tick { name: "Write a question", ticked: chosen.typed, set: move |on| wish.write().typed = on }
            Tick { name: "Blank a word", ticked: chosen.blank, set: move |on| wish.write().blank = on }
            Tick { name: "Choose one", ticked: chosen.choice, set: move |on| wish.write().choice = on }
        }
        label { class: "how-many",
            "How many"
            select {
                onchange: move |event| {
                    if let Ok(count) = event.value().parse() {
                        wish.write().count = count;
                    }
                },
                for count in 1..=5u8 {
                    option { value: "{count}", selected: count == chosen.count, "{count}" }
                }
            }
        }
        if let Some(why) = (asking.missing)() {
            p { class: "failed", role: "alert", {why} }
        }
        if let Some(why) = failed {
            p { class: "failed", role: "alert", {why} }
        }
        button {
            id: ASK,
            r#type: "button",
            onmounted: move |mounted| async move {
                if asking.proposing.peek().proposals().is_empty() {
                    asking.take_focus(mounted).await;
                }
            },
            onclick: move |_| asking.propose.call(quote.clone()),
            "Propose questions"
        }
    }
}

#[component]
fn Tick(name: &'static str, ticked: bool, set: EventHandler<bool>) -> Element {
    rsx! {
        label {
            input {
                r#type: "checkbox",
                checked: ticked,
                onchange: move |event| set.call(event.checked()),
            }
            {name}
        }
    }
}
