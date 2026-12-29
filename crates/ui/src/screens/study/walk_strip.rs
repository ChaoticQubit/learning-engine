use dioxus::prelude::*;

use crate::phase::Phase;
use crate::scenery::light::Light;
use crate::scenery::trail::{HOUSE, round_spot, round_trail};
use crate::screens::scenery::lamp::Lamp;
use crate::screens::scenery::land::Land;
use crate::screens::scenery::walker::Walker;
use crate::session::Session;
use crate::study::result::Tone;
use crate::study::strip::{Strip, light_of, strip};

/// The way of the round at the top: a lamp for each question, and the walker at
/// the one being asked.
#[component]
pub(crate) fn WalkStrip(session: Signal<Session>) -> Element {
    let session = session.read();
    let Strip { stops, walker } = shown(&session);
    let count = stops.len();
    let way = if session.outcomes().len() < session.total() {
        "on-way"
    } else {
        "on-way home-again"
    };
    rsx! {
        div { class: "land round",
            Land { trail: round_trail(count), house: HOUSE,
                for (at, stop) in stops.into_iter().enumerate() {
                    Lamp {
                        key: "{stop.plate}",
                        spot: round_spot(at, count),
                        plate: stop.plate.clone(),
                        light: stop.light,
                        here: stop.here,
                    }
                }
                Walker { class: way, spot: walker }
            }
        }
    }
}

/// The stretch in sight, with the lamp of a mark shown already burning by it.
fn shown(session: &Session) -> Strip {
    let at = session.outcomes().len();
    let ended = session.outcomes().iter();
    let mut lights: Vec<Light> = ended
        .map(|outcome| light_of(outcome.grade, outcome.partly))
        .collect();
    if let Phase::Shown(verdict) = session.phase() {
        lights.push(Tone::of(verdict).light());
    }
    strip(&lights, at, session.total())
}
