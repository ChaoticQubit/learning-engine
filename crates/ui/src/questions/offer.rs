use contract::{CharRange, ModelState, PageView};

use crate::error::BackendError;

/// What a wish for questions is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Page,
    Picked,
}

impl About {
    pub fn button(self) -> &'static str {
        match self {
            Self::Page => "Make questions from this page",
            Self::Picked => "Make questions from the picked words",
        }
    }

    /// Said before the click.
    pub fn line(self) -> &'static str {
        match self {
            Self::Page => "About the whole of this page.",
            Self::Picked => "About the words you picked.",
        }
    }
}

/// The part of a page a wish asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub about: About,
    pub range: CharRange,
}

/// What the page shows about questions by the AI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    NothingToRead,
    Looking,
    Off,
    Failed(BackendError),
    Ask(Target),
}

/// Depends on the page and the picked range only, never on whether the words
/// could be quoted: a passage too long to quote can still be asked about.
pub fn offer(
    model: Option<&Result<ModelState, BackendError>>,
    page: &PageView,
    picked: Option<CharRange>,
) -> Offer {
    let Some(whole) = whole(page) else {
        return Offer::NothingToRead;
    };
    let (about, range) = picked.map_or((About::Page, whole), |range| (About::Picked, range));
    match model {
        None => Offer::Looking,
        Some(Ok(state)) if state.ready => Offer::Ask(Target { about, range }),
        Some(Ok(_)) => Offer::Off,
        Some(Err(why)) => Offer::Failed(why.clone()),
    }
}

fn whole(page: &PageView) -> Option<CharRange> {
    let start = page.words.first()?.range.start();
    let end = page.words.last()?.range.end();
    CharRange::new(start, end).ok()
}
