use std::ops::Range;

const SAME: i32 = 2;
const OTHER: i32 = -2;
const SKIPPED: i32 = -3;
/// Below this a likeness can be chance: about twelve letters in a row.
const LEAST_SCORE: i32 = 24;
/// A table larger than this is not made; no page of a book comes near it.
const MOST_CELLS: usize = 1 << 26;

#[derive(Clone, Copy)]
enum Step {
    Stop,
    Both,
    Read,
    Page,
}

/// The stretch of a reading that is most like a stretch of a page, and which
/// letter of the one stands for which letter of the other.
pub(crate) struct Block {
    pub(crate) read: Range<usize>,
    pub(crate) pairs: Vec<(usize, usize)>,
}

pub(crate) fn best_block(read: &[char], page: &[char]) -> Option<Block> {
    let cells = read.len().saturating_mul(page.len());
    if cells == 0 || cells > MOST_CELLS {
        return None;
    }
    let mut steps = vec![Step::Stop; cells];
    let mut row = vec![0; page.len() + 1];
    let mut best = (0, 0, 0);
    let rows = steps.chunks_mut(page.len());
    for (at, (&letter, steps)) in read.iter().zip(rows).enumerate() {
        let (score, column) = fill(&mut row, steps, letter, page);
        if score > best.0 {
            best = (score, at, column);
        }
    }
    let (score, last, column) = best;
    (score >= LEAST_SCORE).then(|| walk_back(&steps, page.len(), (last, column)))
}

/// Turns the row above into the row of `letter`, and gives its highest score.
fn fill(row: &mut [i32], steps: &mut [Step], letter: char, page: &[char]) -> (i32, usize) {
    let mut best = (0, 0);
    let mut diagonal = 0;
    for (column, (&other, step)) in page.iter().zip(steps).enumerate() {
        let above = row[column + 1];
        let both = diagonal + if letter == other { SAME } else { OTHER };
        let (score, taken) = highest(both, above + SKIPPED, row[column] + SKIPPED);
        *step = taken;
        row[column + 1] = score;
        diagonal = above;
        if score > best.0 {
            best = (score, column);
        }
    }
    best
}

fn highest(both: i32, read: i32, page: i32) -> (i32, Step) {
    let score = both.max(read).max(page);
    if score <= 0 {
        (0, Step::Stop)
    } else if score == both {
        (score, Step::Both)
    } else if score == read {
        (score, Step::Read)
    } else {
        (score, Step::Page)
    }
}

fn walk_back(steps: &[Step], width: usize, end: (usize, usize)) -> Block {
    let (mut row, mut column) = (end.0 + 1, end.1 + 1);
    let mut pairs = Vec::new();
    while row > 0 && column > 0 {
        match steps[(row - 1) * width + column - 1] {
            Step::Stop => break,
            Step::Both => {
                pairs.push((row - 1, column - 1));
                (row, column) = (row - 1, column - 1);
            }
            Step::Read => row -= 1,
            Step::Page => column -= 1,
        }
    }
    Block {
        read: row..end.0 + 1,
        pairs,
    }
}
