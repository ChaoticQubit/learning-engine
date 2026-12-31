use contract::Ask;
use dioxus::prelude::*;

use crate::screens::icon::{Icon, Picture};
use crate::session::Session;
use crate::study::result::{Mark, Tone, marks};

/// The answers as they stand once one is given, in the place of the buttons.
/// Without a `solution` only what the learner said is there.
#[component]
pub(crate) fn Answered(
    session: Signal<Session>,
    solution: Option<String>,
    tone: Option<Tone>,
) -> Element {
    let session = session.read();
    let said = session.said();
    let tiles = match session.card().map(|card| &card.ask) {
        Some(Ask::Choice { options, .. }) => chosen(options, said, solution.as_deref()),
        _ => written(said, solution.as_deref(), tone),
    };
    rsx! {
        ul { class: "options answered",
            for (at, tile) in tiles.into_iter().enumerate() {
                li { key: "{at}", class: "opt {tile.class}",
                    span {
                        if let Some(label) = tile.label {
                            span { class: "said", "{label} " }
                        }
                        {tile.text}
                    }
                    if let Some(picture) = tile.picture {
                        Icon { picture }
                    }
                }
            }
        }
    }
}

struct Tile {
    class: &'static str,
    label: Option<&'static str>,
    text: String,
    picture: Option<Picture>,
}

impl Tile {
    fn right(label: &'static str, text: &str) -> Self {
        Self {
            class: "yes",
            label: Some(label),
            text: text.to_owned(),
            picture: Some(Picture::Yes),
        }
    }
}

fn chosen(options: &[String], said: Option<&str>, solution: Option<&str>) -> Vec<Tile> {
    let marks = marks(options, said, solution.unwrap_or_default());
    let tile = |(option, mark): (&String, Mark)| {
        let (class, label, picture) = match mark {
            Mark::Right => ("yes", Some("Right answer:"), Some(Picture::Yes)),
            Mark::Yours if solution.is_some() => ("no", Some("You said:"), Some(Picture::No)),
            Mark::Yours => ("given", Some("You said:"), None),
            Mark::Rest => ("rest", None, None),
        };
        Tile {
            class,
            label,
            text: option.clone(),
            picture,
        }
    };
    options.iter().zip(marks).map(tile).collect()
}

fn written(said: Option<&str>, solution: Option<&str>, tone: Option<Tone>) -> Vec<Tile> {
    let answer = solution.map(|solution| Tile::right("The answer:", solution));
    let yours = said.filter(|said| Some(*said) != solution).map(|said| {
        let (class, picture) = match tone {
            Some(Tone::Wrong) => ("no", Some(Picture::No)),
            Some(Tone::Partly) => ("part", None),
            Some(Tone::Right | Tone::Guessed) | None => ("given", None),
        };
        Tile {
            class,
            label: Some("You said:"),
            text: said.to_owned(),
            picture,
        }
    });
    answer.into_iter().chain(yours).collect()
}
