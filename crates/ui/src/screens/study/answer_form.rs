use dioxus::prelude::*;

/// What the learner gives, and the button that sends it.
#[component]
pub(crate) fn AnswerForm(onsend: Callback<()>, children: Element) -> Element {
    rsx! {
        form {
            class: "answer",
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                onsend.call(());
            },
            {children}
            button { class: "main", r#type: "submit", "Answer" }
        }
    }
}
