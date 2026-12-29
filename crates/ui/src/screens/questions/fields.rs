use dioxus::prelude::*;

use crate::questions::draft::{Draft, Kind};
use crate::screens::questions::gap_field::GapField;

/// The kind of the question and the fields that kind reads.
#[component]
pub(crate) fn Fields(draft: Signal<Draft>) -> Element {
    let kind = draft().kind;
    let others = match kind {
        Kind::Choice => "Wrong answers, one on each line",
        Kind::Typed | Kind::Cloze => "Also accept, one on each line (optional)",
    };
    rsx! {
        fieldset { class: "kinds",
            legend { "Kind" }
            KindChoice { draft, kind: Kind::Typed, name: "Write a question" }
            KindChoice { draft, kind: Kind::Cloze, name: "Blank a word" }
            KindChoice { draft, kind: Kind::Choice, name: "Choose one" }
        }
        if kind == Kind::Cloze {
            GapField { draft }
        } else {
            PromptFields { draft }
        }
        label { class: "field",
            {others}
            textarea {
                rows: 3,
                value: "{draft().others}",
                oninput: move |event| draft.write().others = event.value(),
            }
        }
    }
}

#[component]
fn KindChoice(draft: Signal<Draft>, kind: Kind, name: &'static str) -> Element {
    let mut draft = draft;
    rsx! {
        label {
            input {
                r#type: "radio",
                name: "kind",
                checked: draft().kind == kind,
                onchange: move |_| draft.write().kind = kind,
            }
            {name}
        }
    }
}

#[component]
fn PromptFields(draft: Signal<Draft>) -> Element {
    let mut draft = draft;
    let answer = match draft().kind {
        Kind::Choice => "Right answer",
        Kind::Typed | Kind::Cloze => "Answer",
    };
    rsx! {
        label { class: "field",
            "Question"
            textarea {
                rows: 2,
                value: "{draft().prompt}",
                oninput: move |event| draft.write().prompt = event.value(),
            }
        }
        label { class: "field",
            {answer}
            input {
                autocomplete: "off",
                value: "{draft().answer}",
                oninput: move |event| draft.write().answer = event.value(),
            }
        }
    }
}
