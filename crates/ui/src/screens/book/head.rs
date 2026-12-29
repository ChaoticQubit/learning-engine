use std::rc::Rc;

use dioxus::prelude::*;

use crate::book::outline::Outline;
use crate::scenery::light::Light;
use crate::scenery::mood::Mood;
use crate::scenery::trail::Spot;
use crate::screens::book::opened::Opened;
use crate::screens::heading::Heading;
use crate::screens::scenery::lamp::Lamp;
use crate::screens::scenery::land::Land;
use crate::screens::scenery::wick::Wick;

/// Where the chapters stand on the trail, and the most lamps of one.
const STANDS: [f64; 3] = [0.38, 0.62, 0.86];
const LAMPS: u32 = 5;

/// The title over the land, with the first chapters that have questions.
#[component]
pub(crate) fn Head(
    title: String,
    facts: String,
    due: bool,
    outline: Rc<Outline>,
    opened: Opened,
) -> Element {
    let mood = if due { Mood::Idle } else { Mood::Asleep };
    let trail = vec![
        (0.0, 0.80),
        (0.2, 0.77),
        (0.38, 0.74),
        (0.62, 0.70),
        (0.86, 0.75),
        (1.0, 0.73),
    ];
    rsx! {
        section { class: "land today book-land",
            Land { trail,
                for (stand, at) in STANDS.into_iter().zip(outline.stops()) {
                    Stop { key: "{at}", at, stand, outline: outline.clone(), opened }
                }
                Wick { mood, plate: "Wick", class: "on-trail" }
            }
            div { class: "head",
                Heading { text: title }
                p { {facts} }
            }
        }
    }
}

#[component]
fn Stop(at: usize, stand: f64, outline: Rc<Outline>, opened: Opened) -> Element {
    let Some(section) = outline.section(at) else {
        return rsx! {};
    };
    let lamps = section.questions.min(LAMPS);
    let answered = lamps - section.due.min(lamps);
    let title = section.title.clone();
    let open = opened.open.read().contains(&at);
    let place = if stand < 0.5 {
        "first"
    } else if stand < 0.8 {
        "second"
    } else {
        "third"
    };
    rsx! {
        for lamp in 0..lamps {
            Lamp {
                key: "{lamp}",
                spot: Spot { x: stand + (f64::from(lamp) - f64::from(lamps - 1) / 2.0) * 0.022, y: 0.72 },
                plate: String::new(),
                light: if lamp < answered { Light::Lit } else { Light::Low },
                here: false,
            }
        }
        button {
            class: "sign {place}",
            r#type: "button",
            aria_label: "Open {title} on the trail",
            aria_expanded: if open { "true" } else { "false" },
            onclick: move |_| opened.show(&outline, at),
            "{title}"
        }
    }
}
