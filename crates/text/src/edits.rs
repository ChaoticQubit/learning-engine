use crate::closeness::Closeness;

const LONGEST_COUNTED: usize = 64;
const TYPO_FROM: usize = 5;
const UNCLEAR_FROM: usize = 9;

/// Judges two unequal words by the edits between them and the expected length.
pub(crate) fn by_edits(expected: &str, typed: &str) -> Closeness {
    let (Some(expected), Some(typed)) = (short(expected), short(typed)) else {
        return Closeness::Different;
    };
    match edit_count(&expected, &typed) {
        1 if expected.len() >= TYPO_FROM => Closeness::Typo,
        2 if expected.len() >= UNCLEAR_FROM => Closeness::Unclear,
        _ => Closeness::Different,
    }
}

fn short(word: &str) -> Option<Vec<char>> {
    let letters: Vec<char> = word.chars().take(LONGEST_COUNTED + 1).collect();
    (letters.len() <= LONGEST_COUNTED).then_some(letters)
}

/// Letters replaced, added, dropped, or neighbours swapped, each counting once.
fn edit_count(expected: &[char], typed: &[char]) -> usize {
    let mut older = vec![0; typed.len() + 1];
    let mut previous: Vec<usize> = (0..=typed.len()).collect();
    for row in 1..=expected.len() {
        let mut current = vec![row; typed.len() + 1];
        for column in 1..=typed.len() {
            let changed = usize::from(expected[row - 1] != typed[column - 1]);
            let mut best = (previous[column - 1] + changed)
                .min(previous[column] + 1)
                .min(current[column - 1] + 1);
            if swapped(expected, typed, (row, column)) {
                best = best.min(older[column - 2] + 1);
            }
            current[column] = best;
        }
        older = std::mem::replace(&mut previous, current);
    }
    previous[typed.len()]
}

fn swapped(expected: &[char], typed: &[char], (row, column): (usize, usize)) -> bool {
    row > 1
        && column > 1
        && expected[row - 1] == typed[column - 2]
        && expected[row - 2] == typed[column - 1]
}
