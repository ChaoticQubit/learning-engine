use super::GraphKind;
use crate::question::{Language, Marks, set_apart};

/// The question about the series of `names`, in the order that its kind gives
/// them, and in the panel of this title when the figure has several.
pub(crate) fn asked(language: Language, kind: GraphKind, names: &[&str], panel: &str) -> String {
    match language {
        Language::English => english(kind, names, panel),
    }
}

/// One option: a place, or the stretch between two.
pub(crate) fn option(language: Language, places: &[&str]) -> String {
    match language {
        Language::English => places.join(" to "),
    }
}

fn english(kind: GraphKind, names: &[&str], panel: &str) -> String {
    let name = |at: usize| set_apart(names.get(at).copied().unwrap_or_default(), Marks::Straight);
    let question = match kind {
        GraphKind::Against => format!(
            "In which of these stretches did {} fall although {} rose?",
            name(0),
            name(1)
        ),
        GraphKind::Both => format!(
            "At which of these is {} above {} but below {}?",
            name(0),
            name(1),
            name(2)
        ),
        GraphKind::Furthest => format!(
            "At which of these are {} and {} furthest apart?",
            name(0),
            name(1)
        ),
        GraphKind::Turned => format!(
            "{} is above {} nearly everywhere. At which of these is it the other way round?",
            name(0),
            name(1)
        ),
    };
    if panel.is_empty() {
        question
    } else {
        format!(
            "Look at the panel {}. {question}",
            set_apart(panel, Marks::Straight)
        )
    }
}
