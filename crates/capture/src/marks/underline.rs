use std::ops::Range;

use super::evidence::Said;
use super::numbers::run as number;
use super::quantile::median;
use super::runs::{fill_holes, runs};
use super::words::{Run, Words};

/// What all frames say of the words that are marked or not as one: a single
/// word, or those that every frame which saw them read as one.
struct Unit {
    words: Range<usize>,
    under: f32,
    onward: f32,
    /// Whether it goes on in one read word to the word after it.
    open: bool,
}

/// The underlined runs of a page from what all its frames say.
pub(crate) fn underlines(said: &[Said], count: u32) -> Vec<Run> {
    let units = units(said, count);
    let under: Vec<f32> = units.iter().map(|unit| unit.under).collect();
    let onward: Vec<f32> = units.iter().map(|unit| unit.onward).collect();
    fill_holes(runs(&under, &onward))
        .into_iter()
        .map(|run| {
            let words: f32 = under[run.clone()].iter().sum();
            let gaps: f32 = onward[run.start..run.end - 1].iter().sum();
            let mean = (words + gaps) / (2 * run.len() - 1) as f32;
            let range = units[run.start].words.start as u32..units[run.end - 1].words.end as u32;
            (
                Words(std::iter::once(range).collect()),
                mean.clamp(0.0, 1.0),
            )
        })
        .collect()
}

fn units(said: &[Said], count: u32) -> Vec<Unit> {
    let mut of_word = vec![Vec::new(); count as usize];
    for one in said {
        of_word[one.word as usize].push(*one);
    }
    let mut units: Vec<Unit> = Vec::new();
    for (word, mut all) in of_word.into_iter().enumerate() {
        let alone = all.iter().any(|one| !one.shared);
        if alone {
            all.retain(|one| !one.shared);
        }
        let open = !all.is_empty() && all.iter().all(|one| one.joined);
        let onward = median(all.iter().filter_map(|one| one.onward).collect()).unwrap_or(0.0);
        match units.last_mut().filter(|unit| unit.open && !alone) {
            Some(unit) => {
                unit.words.end = word + 1;
                (unit.onward, unit.open) = (onward, open);
            }
            None => units.push(Unit {
                words: word..word + 1,
                under: median(all.iter().map(|one| one.under).collect()).unwrap_or(number::UNSEEN),
                onward,
                open,
            }),
        }
    }
    units
}
