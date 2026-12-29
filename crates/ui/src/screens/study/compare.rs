use contract::{BookId, QuestionId, Verdict};
use dioxus::prelude::*;

use crate::page_name::page_name;
use crate::place::Place;
use crate::screens::study::labels::use_labels;

/// What the learner said over the solution, and the passage both come from. The
/// link names its opener, because only then the new window gets the key of this
/// one, and it leads nowhere but into the app.
#[component]
pub(crate) fn Compare(
    said: Option<String>,
    verdict: Verdict,
    question: Option<QuestionId>,
) -> Element {
    let labels = use_labels(verdict.book);
    rsx! {
        dl { class: "compare",
            if let Some(said) = said {
                dt { "You said" }
                dd { {said} }
            }
            dt { "The answer" }
            dd { {verdict.solution} }
        }
        for quote in verdict.quotes {
            figure { class: "source",
                blockquote { "{quote.text}" }
                if let Some((book, labels)) = verdict.book.zip(labels.as_ref()) {
                    figcaption {
                        a {
                            href: opened_at(book, quote.page.get(), question).address(),
                            target: "_blank",
                            rel: "opener",
                            "{page_name(quote.page.get(), labels)}"
                        }
                    }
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
