use contract::{BookId, QuestionId, Verdict};
use dioxus::prelude::*;

use crate::page_name::page_name;
use crate::place::Place;
use crate::screens::icon::{Icon, Picture};
use crate::screens::study::labels::use_labels;

/// The words of the book the answer comes from. Pressing them opens the book
/// there. The link names its opener, because only then the new window gets the
/// key of this one, and it leads nowhere but into the app.
#[component]
pub(crate) fn Passage(verdict: Verdict, question: Option<QuestionId>) -> Element {
    let labels = use_labels(verdict.book);
    rsx! {
        for quote in verdict.quotes {
            figure { class: "source",
                if let Some((book, labels)) = verdict.book.zip(labels.as_ref()) {
                    a {
                        href: opened_at(book, quote.page.get(), question).address(),
                        target: "_blank",
                        rel: "opener",
                        blockquote { "{quote.text}" }
                        span { class: "from",
                            "{page_name(quote.page.get(), labels)}"
                            Icon { picture: Picture::Go }
                        }
                    }
                } else {
                    blockquote { "{quote.text}" }
                }
            }
        }
    }
}

/// The page of a passage, which is marked when the question is known.
fn opened_at(book: BookId, page: u32, question: Option<QuestionId>) -> Place {
    match question {
        Some(question) => Place::Passage {
            book,
            page,
            question,
        },
        None => Place::Page { book, page },
    }
}
