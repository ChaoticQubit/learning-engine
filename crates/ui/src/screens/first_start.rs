use dioxus::prelude::*;

use crate::place::Place;
use crate::scenery::mood::Mood;
use crate::scenery::trail::Spot;
use crate::screens::heading::Heading;
use crate::screens::icon::{Icon, Picture};
use crate::screens::scenery::land::Land;
use crate::screens::scenery::walker::Walker;
use crate::screens::scenery::wick::Wick;

/// Today before there is any book.
#[component]
pub(crate) fn FirstStart() -> Element {
    let trail = vec![
        (0.0, 0.76),
        (0.25, 0.72),
        (0.47, 0.77),
        (0.75, 0.52),
        (1.0, 0.47),
    ];
    rsx! {
        div { class: "land tall",
            Land { trail, house: Spot { x: 0.955, y: 0.50 },
                Walker { class: "mid-way" }
            }
        }
        section { class: "first",
            p { class: "bubble", "No books yet. I checked behind the trees." }
            Wick { mood: Mood::Idle, plate: "Pet Wick", class: "large" }
            Heading { text: "Which book do we walk first?" }
            a { class: "button main", href: Place::Books.address(),
                "Add a book"
                Icon { picture: Picture::Go }
            }
            p { class: "quiet", "A PDF is enough." }
        }
    }
}
