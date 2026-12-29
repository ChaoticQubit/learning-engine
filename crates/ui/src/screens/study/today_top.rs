use dioxus::prelude::*;

use crate::scenery::light::Light;
use crate::scenery::mood::Mood;
use crate::scenery::trail::{Spot, today_spot, today_trail};
use crate::screens::heading::Heading;
use crate::screens::icon::{Icon, Picture};
use crate::screens::scenery::lamp::Lamp;
use crate::screens::scenery::land::Land;
use crate::screens::scenery::walker::Walker;
use crate::screens::scenery::wick::Wick;
use crate::study::walk::Walk;

/// The top of Today. It only shows, so that a look can replace it.
#[component]
pub(crate) fn TodayTop(walk: Walk, action: String, href: String) -> Element {
    let due = !walk.lamps.is_empty();
    let (mood, walker) = if due {
        (Mood::Idle, "start")
    } else {
        (Mood::Asleep, "home")
    };
    rsx! {
        section { class: "land today",
            Land { trail: today_trail(), house: Spot { x: 0.955, y: 0.42 },
                for (at, plate) in walk.lamps.iter().enumerate() {
                    Lamp {
                        key: "{plate}",
                        spot: today_spot(at),
                        plate: plate.clone(),
                        light: Light::Low,
                        here: false,
                    }
                }
                Walker { class: walker, spot: None }
                Wick { mood, plate: "Wick", class: "on-trail" }
            }
            div { class: "head",
                Heading { text: walk.title }
                a { class: "button main", href,
                    {action}
                    Icon { picture: Picture::Go }
                }
                if let Some(note) = walk.note {
                    p { {note} }
                }
            }
        }
    }
}
