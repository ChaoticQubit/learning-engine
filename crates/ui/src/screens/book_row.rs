use std::rc::Rc;

use dioxus::prelude::*;

use crate::scenery::cover::Cover;
use crate::score_shown::{ScoreShown, ScoreWords};
use crate::screens::cover_art::CoverArt;

/// One book in the list. It only shows, so that a look can replace it.
#[component]
pub(crate) fn BookRow(
    title: String,
    cover: Cover,
    href: String,
    questions: String,
    score: ScoreShown,
    retry: EventHandler<()>,
) -> Element {
    rsx! {
        li { class: "book",
            CoverArt { cover }
            span { class: "book-title", {title.clone()} }
            div { class: "book-links",
                a { class: "button", href: href.clone(), aria_label: "Open {title}", "Open" }
                a { class: "button", href, aria_label: "Make questions with AI from {title}", "Make questions with AI" }
                a { class: "button", href: questions, aria_label: "Questions of {title}", "Questions" }
            }
            Score { title: title.clone(), shown: score, retry, brief: false }
        }
    }
}

/// The button to try again goes away once the score arrives, so the focus
/// moves to the place of the score before that.
#[component]
pub(crate) fn Score(
    title: String,
    shown: ScoreShown,
    retry: EventHandler<()>,
    brief: bool,
) -> Element {
    let mut place = use_signal(|| None::<Rc<MountedData>>);
    let again = move |()| async move {
        let mounted = place.cloned();
        if let Some(mounted) = mounted {
            drop(mounted.set_focus(true).await);
        }
        retry.call(());
    };
    rsx! {
        div {
            class: "score",
            tabindex: "-1",
            onmounted: move |mounted| place.set(Some(mounted.data())),
            ScoreText { title, shown, again, brief }
        }
    }
}

#[component]
fn ScoreText(title: String, shown: ScoreShown, again: EventHandler<()>, brief: bool) -> Element {
    match shown {
        ScoreShown::Waiting => rsx! { span { role: "status", "Reading the score…" } },
        ScoreShown::NoQuestions => rsx! { span { "No questions yet" } },
        ScoreShown::Known(words) if brief => rsx! { Brief { words } },
        ScoreShown::Known(words) => rsx! { Full { words } },
        ScoreShown::Failed(why) => rsx! {
            span { role: "alert", "{why}" }
            button {
                r#type: "button",
                aria_label: "Try again to read the score of {title}",
                onclick: move |_| again.call(()),
                "Try again"
            }
        },
    }
}

#[component]
fn Full(words: ScoreWords) -> Element {
    rsx! {
        strong { "{words.points}" }
        span { "{words.answered}" }
        span { "{words.due}" }
        if let Some(unreadable) = words.unreadable {
            span { "{unreadable}" }
        }
    }
}

#[component]
fn Brief(words: ScoreWords) -> Element {
    rsx! {
        span { "{words.lasts}" }
        span { "{words.due}" }
        if let Some(unreadable) = words.unreadable {
            span { "{unreadable}" }
        }
    }
}
