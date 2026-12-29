use dioxus::prelude::*;

use crate::screens::questions::drafts::asking::Asking;

/// The kinds and how many. Looks and input only.
#[component]
pub(crate) fn WishFields(asking: Asking) -> Element {
    let mut wish = asking.wish;
    let chosen = wish();
    rsx! {
        fieldset { class: "kinds",
            legend { "Kinds the AI may propose" }
            Tick { name: "Written answer", ticked: chosen.typed, set: move |on| wish.write().typed = on }
            Tick { name: "Blanked word", ticked: chosen.blank, set: move |on| wish.write().blank = on }
            Tick { name: "Choice", ticked: chosen.choice, set: move |on| wish.write().choice = on }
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
