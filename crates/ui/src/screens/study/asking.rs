use contract::Ask;
use dioxus::prelude::*;

use crate::event::{Event, Given};
use crate::new_id::new_id;
use crate::screens::study::attempt::Attempt;
use crate::screens::study::focus::take_focus;
use crate::session::Session;
use crate::study::ask_text::ask_text;

/// One question, waiting for the reply.
#[component]
pub(crate) fn Asking(session: Signal<Session>, step: Callback<Event>, attempt: Attempt) -> Element {
    let ask = session.read().card().map(|card| card.ask.clone());
    use_hook(|| attempt.begin());
    let reply = use_callback(move |given| {
        step.call(Event::Reply {
            id: new_id(),
            given,
            help: attempt.help(),
            taken_ms: attempt.taken_ms(),
        });
    });
    let Some(ask) = ask else {
        return rsx! {};
    };
    let chooses = matches!(ask, Ask::Choice { .. });
    rsx! {
        h1 {
            id: "question",
            tabindex: "-1",
            onmounted: move |mounted| async move {
                if chooses {
                    take_focus(mounted).await;
                }
            },
            {ask_text(&ask)}
        }
        label { class: "guess",
            input {
                r#type: "checkbox",
                checked: attempt.is_guess(),
                onchange: move |event| attempt.guess(event.checked()),
            }
            "I am guessing"
        }
        if let Ask::Choice { options, .. } = ask {
            Options { options, reply }
        } else {
            Typed { reply }
        }
        button {
            r#type: "button",
            aria_keyshortcuts: if chooses { "0" },
            onclick: move |_| reply.call(Given::Unknown),
            {if chooses { "I do not know (0)" } else { "I do not know" }}
        }
    }
}

#[component]
fn Options(options: Vec<String>, reply: Callback<Given>) -> Element {
    rsx! {
        ol { class: "options",
            for (index, option) in options.into_iter().enumerate() {
                li { key: "{index}",
                    button {
                        r#type: "button",
                        aria_keyshortcuts: "{index + 1}",
                        onclick: move |_| reply.call(Given::Option(index)),
                        "{index + 1}. {option}"
                    }
                }
            }
        }
    }
}

#[component]
fn Typed(reply: Callback<Given>) -> Element {
    let mut text = use_signal(String::new);
    rsx! {
        form {
            class: "answer",
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                reply.call(Given::Text(text()));
            },
            label { class: "field",
                "Your answer"
                input {
                    autocomplete: "off",
                    aria_describedby: "question",
                    required: true,
                    value: "{text}",
                    onmounted: take_focus,
                    oninput: move |event| text.set(event.value()),
                }
            }
            button { class: "main", r#type: "submit", "Answer" }
        }
    }
}
