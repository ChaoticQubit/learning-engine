use std::rc::Rc;

use dioxus::prelude::*;

use crate::picking::Picking;
use crate::screens::page::leaf::Loaded;
use crate::selection::Step;

/// The keyboard's steps for those who tap.
#[component]
pub(crate) fn WordButtons(loaded: Rc<Loaded>, picking: Signal<Picking>) -> Element {
    let steps = [
        (Step::Previous, "Word before"),
        (Step::Next, "Word after"),
        (Step::Shorter, "One word less"),
        (Step::Longer, "One word more"),
    ];
    rsx! {
        div { class: "word-buttons", role: "group", aria_label: "Choose words",
            for (step, name) in steps {
                StepButton { key: "{name}", loaded: Rc::clone(&loaded), picking, step, name }
            }
        }
    }
}

#[component]
fn StepButton(
    loaded: Rc<Loaded>,
    picking: Signal<Picking>,
    step: Step,
    name: &'static str,
) -> Element {
    let mut picking = picking;
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| picking.set(picking().step(&loaded.view, step)),
            {name}
        }
    }
}
