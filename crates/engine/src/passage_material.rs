use contract::{CharRange, Code, PageIndex, PageView, QuestionKind, Wanted};
use feature_drafts::{Material, Surroundings, surroundings};
use feature_library::passage;

use crate::EngineError;

pub(crate) fn one_of_any_kind() -> Wanted {
    let kinds = vec![
        QuestionKind::Typed,
        QuestionKind::Blank,
        QuestionKind::Choice,
    ];
    Wanted::new(kinds, 1).expect("one question of three kinds")
}

/// The material of a run of ranges: its marked words are those of the ranges,
/// without what lies between them.
pub(crate) fn marked_material(
    page: PageIndex,
    view: &PageView,
    ranges: &[CharRange],
    title: String,
) -> Result<Material, EngineError> {
    let none = || EngineError::new(Code::NotReadable, "the mark has no text");
    let (first, last) = ranges.first().zip(ranges.last()).ok_or_else(none)?;
    let whole = CharRange::new(first.start(), last.end()).map_err(|_| none())?;
    let words = ranges
        .iter()
        .map(|&range| passage(page, view, range).map(|one| one.text));
    let marked = words.collect::<Result<Vec<_>, _>>()?.join(" ");
    Ok(Material {
        marked,
        ..material(page, view, whole, title)?
    })
}

/// The mark in its sentences, with what stands around them. The mark alone,
/// when its sentences are more than can be asked about.
pub(crate) fn material(
    page: PageIndex,
    view: &PageView,
    range: CharRange,
    title: String,
) -> Result<Material, EngineError> {
    let mark = passage(page, view, range)?;
    let marked = mark.text.clone();
    let around = surroundings(&view.text, mark.range);
    let around =
        around.and_then(|around| Some((passage(page, view, around.sentences).ok()?, around)));
    let (passage, before, after) = match around {
        Some((held, Surroundings { before, after, .. })) => (held, before, after),
        None => (mark, String::new(), String::new()),
    };
    Ok(Material {
        passage,
        marked,
        before,
        after,
        title,
        section: None,
    })
}
