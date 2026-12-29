use dioxus::prelude::*;

/// A small drawing beside words, which say the same without it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Picture {
    Go,
    On,
    Plus,
    Document,
    Yes,
    No,
}

impl Picture {
    fn path(self) -> &'static str {
        match self {
            Self::Go => "M3.5 10h12M10.5 4.5L16 10l-5.5 5.5",
            Self::On => "M8 4.5l5.5 5.5L8 15.5",
            Self::Plus => "M10 4v12M4 10h12",
            Self::Document => "M4 2h8l4 4v12H4zM12 2v4h4M7 10h6M7 13h6",
            Self::Yes => "M4 10.5l4 4 8-9",
            Self::No => "M5 5l10 10M15 5L5 15",
        }
    }
}

#[component]
pub(crate) fn Icon(picture: Picture) -> Element {
    rsx! {
        svg { class: "icon", view_box: "0 0 20 20", "aria-hidden": "true",
            path { d: picture.path() }
        }
    }
}
