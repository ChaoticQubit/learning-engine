use dioxus::prelude::*;

use crate::scenery::mood::Mood;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::pick::bar::Bar;
use crate::screens::pick::pick_book::PickBook;
use crate::screens::scenery::wick::Wick;
use crate::screens::strip::Strip;

/// Ticking books, chapters and sections in any mix.
#[component]
pub(crate) fn PickScreen() -> Element {
    let books = use_load("your books", |backend| async move { backend.books().await });
    let turn = use_signal(|| 0_u32);
    let cards = match books {
        Ok((cards, _)) => cards,
        Err(shown) => return shown,
    };
    rsx! {
        Strip { step: "mid-way" }
        section { class: "pick",
            div { class: "by",
                Wick { mood: Mood::Idle, plate: "Pet Wick", class: "small" }
                p { class: "bubble side", "Where to? Tick what you like." }
            }
            Heading { text: "What do we practise?" }
            if cards.is_empty() {
                p { class: "empty", "No books yet. Add a PDF to begin." }
            }
            ul { class: "nodes",
                for card in cards {
                    PickBook { key: "{card.id.uuid()}-{turn}", book: card.id, title: card.title }
                }
            }
        }
        Bar { turn }
    }
}
