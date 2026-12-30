use contract::{CharRange, PageIndex, PageView};
use feature_drafts::{Material, Surroundings, surroundings};
use feature_library::passage;

use crate::EngineError;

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
