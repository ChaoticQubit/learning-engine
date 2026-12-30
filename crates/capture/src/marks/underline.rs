use std::ops::Range;

use super::evidence::Said;
use super::numbers::run as number;
use super::quantile::median;
use super::runs::{fill_holes, runs};

/// Marked words of a page and how sure their mark is, from 0 to 1.
pub(crate) type Run = (Range<u32>, f32);

/// The underlined runs of a page from what all its frames say.
pub(crate) fn underlines(said: &[Said], count: u32) -> Vec<Run> {
    let mut under = vec![Vec::new(); count as usize];
    let mut onward = vec![Vec::new(); count as usize];
    for one in said {
        under[one.word as usize].push(one.under);
        onward[one.word as usize].extend(one.onward);
    }
    let under: Vec<f32> = under
        .into_iter()
        .map(|all| median(all).unwrap_or(number::UNSEEN))
        .collect();
    let onward: Vec<f32> = onward
        .into_iter()
        .map(|all| median(all).unwrap_or(0.0))
        .collect();
    fill_holes(runs(&under, &onward))
        .into_iter()
        .map(|run| {
            let words: f32 = under[run.clone()].iter().sum();
            let gaps: f32 = onward[run.start..run.end - 1].iter().sum();
            let mean = (words + gaps) / (2 * run.len() - 1) as f32;
            let range = run.start as u32..run.end as u32;
            (range, mean.clamp(0.0, 1.0))
        })
        .collect()
}
