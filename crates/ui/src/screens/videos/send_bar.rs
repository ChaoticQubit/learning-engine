use contract::BookId;
use dioxus::prelude::*;

use crate::scenery::mood::Mood;
use crate::screens::heading::Heading;
use crate::screens::videos::film_button::FilmButton;
use crate::screens::videos::reading::Told;
use crate::screens::videos::uploads::Uploads;
use crate::videos::sending::{Sending, sent_words};

/// How much of the video has arrived, or why it did not.
#[component]
pub(crate) fn SendBar(book: BookId, sending: Sending) -> Element {
    let uploads = use_context::<Uploads>();
    match sending {
        Sending::Going { sent, total } => rsx! {
            Told { mood: Mood::Chewing, line: "Carrying your video over.",
                Heading { text: "Sending your video" }
                progress { max: "{total}", value: "{sent}", aria_label: "Sent" }
                p { class: "quiet", {sent_words(sent, total)} }
                div { class: "actions",
                    button { r#type: "button", onclick: move |_| uploads.stop(), "Stop" }
                }
            }
        },
        Sending::Broken => rsx! {
            Told { mood: Mood::Sad, line: "I dropped it on the way.",
                Heading { text: "The connection broke" }
                p { class: "quiet", role: "alert", "Your video did not arrive." }
                div { class: "actions",
                    button {
                        class: "main",
                        r#type: "button",
                        onclick: move |_| uploads.again(),
                        "Send it again"
                    }
                    button { r#type: "button", onclick: move |_| uploads.stop(), "Cancel" }
                }
            }
        },
        Sending::Refused(why) => rsx! {
            Told { mood: Mood::Sad, line: "I cannot carry this one.",
                Heading { text: "Not sent" }
                p { role: "alert", {why} }
                FilmButton { book, label: "Choose another video", how: false }
            }
        },
    }
}
