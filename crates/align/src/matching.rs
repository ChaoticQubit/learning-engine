use std::ops::Range;

use crate::local::{LEAST_LETTERS, MOST_CELLS, best_block};

/// How many letters on each side tell whether a letter's place can be trusted.
const AROUND: usize = 6;
/// Fewer letters than this side by side, with a gap on both ends, are chance.
const LEAST_RUN: usize = 3;

/// For each letter of the reading, the letter of the page it stands for. The
/// whole reading is laid on the whole page: first the longest like stretch,
/// then every run of letters it left out, so that a line read twice and columns
/// read in another order than the page's text are found too.
pub(crate) fn matched(read: &[char], page: &[char]) -> Vec<Option<usize>> {
    let mut places = vec![None; read.len()];
    let mut left = pieces(read.len(), MOST_CELLS / page.len().max(1));
    while let Some(stretch) = left.pop() {
        let Some(block) = best_block(&read[stretch.clone()], page) else {
            continue;
        };
        let found = &read[stretch.clone()];
        let sure = trusted(found, page, &without_strays(&block));
        if sure.is_empty() {
            continue;
        }
        for (at, on_page) in sure {
            places[stretch.start + at] = Some(on_page);
        }
        left.extend(unplaced(&places, stretch));
    }
    places
}

/// Pieces of about the same length, about `most` letters or fewer, so that the
/// last one is never too short to be given a place.
fn pieces(letters: usize, most: usize) -> Vec<Range<usize>> {
    let count = letters.div_ceil(most.max(2 * LEAST_LETTERS)).max(1);
    let edge = |piece: usize| piece * letters / count;
    (0..count)
        .map(|piece| edge(piece)..edge(piece + 1))
        .collect()
}

/// The runs of `stretch` without a place that are long enough to be given one.
fn unplaced(places: &[Option<usize>], stretch: Range<usize>) -> Vec<Range<usize>> {
    let mut start = stretch.start;
    let runs = places[stretch].split(Option::is_some).map(|run| {
        let range = start..start + run.len();
        start = range.end + 1;
        range
    });
    runs.filter(|run| run.len() >= LEAST_LETTERS).collect()
}

/// The pairs of a block among letters that are mostly the same. A block reaches
/// over a line read twice by pairing it with whatever stands there.
fn trusted(read: &[char], page: &[char], block: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut same = vec![0_u32; read.len()];
    for &(at, on_page) in block {
        same[at] = u32::from(read[at] == page[on_page]);
    }
    let mostly = |&(at, _): &(usize, usize)| {
        let near = &same[at.saturating_sub(AROUND)..read.len().min(at + AROUND + 1)];
        near.iter().sum::<u32>() as usize * 2 > near.len()
    };
    block.iter().copied().filter(mostly).collect()
}

/// The pairs that stand side by side with others in the reading and on the page.
/// A wrong letter does not end such a run, a letter too many or too few does.
fn without_strays(block: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut pairs = block.to_vec();
    pairs.sort_unstable();
    let runs = pairs.chunk_by(|a, b| a.0 + 1 == b.0 && a.1 + 1 == b.1);
    let long = runs.filter(|run| run.len() >= LEAST_RUN);
    long.flatten().copied().collect()
}
