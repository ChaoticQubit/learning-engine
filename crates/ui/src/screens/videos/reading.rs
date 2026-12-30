use contract::{VideoProgress, VideoState};
use dioxus::prelude::*;

use crate::scenery::mood::Mood;
use crate::screens::scenery::wick::Wick;
use crate::screens::videos::pressed::{Press, Why, use_pressed};
use crate::screens::videos::watched::Watched;
use crate::videos::told::{found_words, share, step_words};

/// Wick with a line.
#[component]
pub(crate) fn Says(mood: Mood, line: &'static str) -> Element {
    rsx! {
        div { class: "by",
            Wick { mood, plate: "Pet Wick", class: "small" }
            p { class: "bubble side", {line} }
        }
    }
}

/// Wick with a line, over the card of the step.
#[component]
pub(crate) fn Told(mood: Mood, line: &'static str, children: Element) -> Element {
    rsx! {
        Says { mood, line }
        section { class: "panel", {children} }
    }
}

/// How far the program is with a video, and the way to stop it.
#[component]
pub(crate) fn Reading(video: VideoProgress, watched: Watched) -> Element {
    let id = video.id;
    let (press, failed, _) = use_pressed(watched);
    rsx! {
        Told { mood: Mood::Chewing, line: "Reading your pages. Hold on.",
            div { role: "status",
                h1 { tabindex: "-1", {step_words(&video)} }
            }
            Bar { share: share(&video) }
            if let Some(found) = found_words(&video) {
                p { {found} }
            }
            p { class: "quiet", "You can leave. The book keeps your place." }
            div { class: "actions",
                button { r#type: "button", onclick: move |_| press.call(Press::StopVideo(id)), "Stop" }
            }
            Why { failed }
        }
    }
}

/// A bar that is endless while there is nothing to count.
#[component]
pub(crate) fn Bar(share: Option<(u32, u32)>) -> Element {
    match share {
        Some((done, all)) => rsx! {
            progress { max: "{all}", value: "{done}", aria_label: "Done" }
        },
        None => rsx! {
            progress { aria_label: "Working" }
        },
    }
}

/// A video that does not go on by itself.
#[component]
pub(crate) fn Halted(video: VideoProgress, watched: Watched) -> Element {
    let id = video.id;
    let (press, failed, _) = use_pressed(watched);
    let broke = video.state == VideoState::Failed;
    let go_on = if broke { "Try again" } else { "Go on" };
    rsx! {
        h2 { role: "status", {step_words(&video)} }
        if let Some(why) = video.failure.clone() {
            p { class: "quiet", {why} }
        }
        div { class: "actions",
            button {
                class: "main",
                r#type: "button",
                onclick: move |_| press.call(Press::ResumeVideo(id)),
                {go_on}
            }
        }
        Why { failed }
    }
}
