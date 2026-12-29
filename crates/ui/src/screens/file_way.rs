use dioxus::html::{FileData, HasFileData};
use dioxus::prelude::*;

use crate::screens::icon::{Icon, Picture};

/// The raised card that takes a PDF, chosen or dropped on it.
#[component]
pub(crate) fn FileWay(round: u32, busy: bool, choose: EventHandler<Vec<FileData>>) -> Element {
    rsx! {
        label {
            class: "drop",
            ondragover: move |event| event.prevent_default(),
            ondrop: move |event| {
                event.prevent_default();
                choose.call(event.files());
            },
            Icon { picture: Picture::Document }
            b { "A book" }
            span { class: "quiet", "A PDF from this computer, or drop it here." }
            span { class: "verb",
                "Choose a PDF"
                Icon { picture: Picture::Go }
            }
            for round in [round] {
                input {
                    key: "{round}",
                    r#type: "file",
                    accept: "application/pdf,.pdf",
                    disabled: busy,
                    onchange: move |event: FormEvent| choose.call(event.files()),
                }
            }
        }
    }
}
