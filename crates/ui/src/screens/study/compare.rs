use contract::Verdict;
use dioxus::prelude::*;

use crate::page_name::page_name;
use crate::place::Place;
use crate::screens::study::labels::use_labels;

/// What the learner said over the solution, and the passage both come from. The
/// link names its opener, because only then the new window gets the key of this
/// one, and it leads nowhere but into the app.
#[component]
pub(crate) fn Compare(said: Option<String>, verdict: Verdict) -> Element {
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
                            href: Place::Page { book, page: quote.page.get() }.address(),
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
