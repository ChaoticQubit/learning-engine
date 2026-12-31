use contract::BookId;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{File, HtmlInputElement};

use crate::place::Place;
use crate::screens::address::go;
use crate::screens::videos::uploads::Uploads;

const HOW: &str = "Film one page after another. Hold still for a moment, with the whole page in the \
                   picture.";

/// Chooses a video, or films one on a phone, and starts to send it.
#[component]
pub(crate) fn FilmButton(
    book: BookId,
    #[props(default = "Add a video of my marks")] label: &'static str,
    #[props(default = true)] how: bool,
    /// Set where another button is the one to press.
    #[props(default)]
    plain: bool,
) -> Element {
    let uploads = use_context::<Uploads>();
    let id = if how { "film" } else { "film-again" };
    rsx! {
        div { class: "filming",
            label { class: if plain { "button film" } else { "button main film" },
                {label}
                input {
                    id,
                    r#type: "file",
                    accept: "video/mp4,video/quicktime",
                    onchange: move |_| {
                        if let Some(file) = chosen(id) {
                            uploads.send(book, file);
                            go(Place::Marks { book });
                        }
                    },
                }
            }
            if how {
                p { class: "quiet", {HOW} }
            }
        }
    }
}

/// The file picked in the input `id`, which is emptied, so that the same file
/// can be picked again.
fn chosen(id: &str) -> Option<File> {
    let document = web_sys::window()?.document()?;
    let input = document.get_element_by_id(id)?;
    let input: HtmlInputElement = input.dyn_into().ok()?;
    let file = input.files()?.get(0);
    input.set_value("");
    file
}
