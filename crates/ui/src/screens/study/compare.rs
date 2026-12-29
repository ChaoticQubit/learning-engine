use contract::Verdict;
use dioxus::prelude::*;

use crate::place::Place;

/// What the learner said over the solution, and the passage both come from. The
/// link names its opener, because only then the new window gets the key of this
/// one, and it leads nowhere but into the app.
#[component]
pub(crate) fn Compare(said: Option<String>, verdict: Verdict) -> Element {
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
                if let Some(book) = verdict.book {
                    figcaption {
                        a {
                            href: Place::Page { book, page: quote.page.get() }.address(),
                            target: "_blank",
                            rel: "opener",
                            "Page {quote.page.get() + 1} of the book"
                        }
                    }
                }
            }
        }
    }
}
