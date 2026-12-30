use super::LineKind;
use crate::question::{Language, Marks, set_apart};

/// The names are set apart as the figure writes them. `arrows` says that the
/// drawing has heads, so that a reader follows them.
pub(super) fn wording(
    language: Language,
    kind: LineKind,
    names: [&str; 2],
    arrows: bool,
) -> String {
    match language {
        Language::English => english(kind, names, arrows),
    }
}

fn english(kind: LineKind, names: [&str; 2], arrows: bool) -> String {
    let [from, other] = names.map(|name| set_apart(name, Marks::Curly));
    let lines = if arrows { "arrows" } else { "lines" };
    let fails = |ending: &str| {
        format!("{other} fails. Following the {lines} from {from}, which of these {ending}?")
    };
    match kind {
        LineKind::Fails => fails("can no longer be reached"),
        LineKind::Still => fails("can still be reached"),
        LineKind::Way => {
            format!("Following the {lines} from {from} to {other}, which of these is on every way?")
        }
    }
}
