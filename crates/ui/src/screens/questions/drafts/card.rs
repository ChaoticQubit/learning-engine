use contract::{BookId, NewQuestion};
use dioxus::prelude::*;

use crate::place::Place;
use crate::questions::draft::Draft;
use crate::questions::proposal::{Answer, Proposal, Shown, shown};
use crate::screens::icon::{Icon, Picture};
use crate::screens::more::More;
use crate::screens::questions::drafts::asking::Asking;
use crate::screens::questions::form::{QuestionForm, Writing};
use crate::screens::questions::item::Action;

/// One proposal: to be kept, changed or removed.
#[component]
pub(crate) fn Card(proposal: Proposal, book: BookId, asking: Asking) -> Element {
    let mut focus = asking.focus;
    let mut proposing = asking.proposing;
    let id = proposal.question.id;
    if proposal.changing {
        return rsx! {
            li { class: "question",
                QuestionForm {
                    writing: writing(&proposal.question),
                    proposal: proposal.question,
                    done: move |card: contract::QuestionCard| {
                        focus.set(Some((id, "Kept")));
                        proposing.write().kept(id, card.content);
                    },
                    cancel: move |()| {
                        focus.set(Some((id, "Change")));
                        proposing.write().change(id, false);
                    },
                }
            }
        };
    }
    let text = shown(&proposal.question);
    let name = text.question.clone();
    let busy = proposal.keeping;
    rsx! {
        li { class: "question",
            Proposed { text }
            if proposal.kept {
                p {
                    tabindex: "-1",
                    onmounted: move |mounted| async move {
                        if *focus.peek() == Some((id, "Kept")) {
                            focus.set(None);
                            drop(mounted.set_focus(true).await);
                        }
                    },
                    "Kept. "
                    a { href: Place::Questions { book }.address(), "See the questions of this book" }
                }
            } else {
                if let Some(why) = proposal.failed {
                    p { class: "failed", role: "alert", {why} }
                }
                div { class: "actions",
                    Action { id, name: "Keep", text: name.clone(), busy, focus, press: move |()| asking.keep.call(id) }
                    Action { id, name: "Remove", text: name.clone(), busy, focus, press: move |()| asking.remove(id) }
                    More { open: *focus.peek() == Some((id, "Change")),
                        Action { id, name: "Change", text: name, busy, focus, press: move |()| proposing.write().change(id, true) }
                    }
                }
            }
        }
    }
}

/// The question, answer and words of a proposal. Looks only.
#[component]
fn Proposed(text: Shown) -> Element {
    rsx! {
        p { class: "question-text", "{text.question}" }
        match text.answer {
            Answer::Written(answer) => rsx! { p { class: "solved", "Answer: {answer}" } },
            Answer::Choice { options, right } => rsx! { Options { options, right } },
        }
        for words in text.quoted {
            blockquote { class: "quoted", tabindex: "0", "{words}" }
        }
    }
}

/// The options as they will be asked. The right one says so in words and
/// with a tick, not by colour alone.
#[component]
fn Options(options: Vec<String>, right: usize) -> Element {
    rsx! {
        ul { class: "options answered",
            for (at, option) in options.into_iter().enumerate() {
                li { key: "{at}", class: if at == right { "opt yes" } else { "opt" },
                    span {
                        if at == right {
                            span { class: "said", "Right answer: " }
                        }
                        {option}
                    }
                    if at == right {
                        Icon { picture: Picture::Yes }
                    }
                }
            }
        }
    }
}

fn writing(question: &NewQuestion) -> Writing {
    let passage = question.quotes.first();
    let passage = passage.map_or("", |quote| quote.text.as_str());
    Writing {
        book: question.book,
        start: Draft::from_proposal(&question.content, passage),
        quotes: question.quotes.clone(),
        replaces: None,
    }
}
