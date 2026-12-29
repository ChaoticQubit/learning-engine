use std::ops::Range;

use crate::local::best_block;

/// For each letter of the reading, the letter of the page it stands for. The
/// whole reading is laid on the whole page: first the longest like stretch,
/// then what is left before and after it, so that columns read in another order
/// than the page's text are found too.
pub(crate) fn matched(read: &[char], page: &[char]) -> Vec<Option<usize>> {
    let mut places = vec![None; read.len()];
    let mut left: Vec<Range<usize>> = std::iter::once(0..read.len()).collect();
    while let Some(stretch) = left.pop() {
        let Some(block) = best_block(&read[stretch.clone()], page) else {
            continue;
        };
        for (at, on_page) in block.pairs {
            places[stretch.start + at] = Some(on_page);
        }
        left.push(stretch.start..stretch.start + block.read.start);
        left.push(stretch.start + block.read.end..stretch.end);
    }
    places
}
