use contract::Ask;
use dioxus::prelude::*;

use crate::event::{Event, Given};
use crate::new_id::new_id;
use crate::screens::study::attempt::Attempt;
use crate::screens::study::choices::Choices;
use crate::screens::study::focus::take_focus;
use crate::screens::study::more::More;
use crate::session::Session;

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
        if let Ask::Choice { options, .. } = ask {
            Choices { options, reply }
        } else {
            Typed { reply }
        }
        div { class: "actions",
            button {
                r#type: "button",
                aria_keyshortcuts: if chooses { "0" },
                onclick: move |_| reply.call(Given::Unknown),
                "I do not know"
                if chooses {
                    kbd { aria_hidden: "true", "0" }
                }
            }
            More {
                label { class: "guess",
                    input {
                        r#type: "checkbox",
                        checked: attempt.is_guess(),
                        onchange: move |event| attempt.guess(event.checked()),
                    }
                    "I am guessing"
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
