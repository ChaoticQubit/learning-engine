use std::ops::Range;

use super::numbers::run as number;

/// The runs of marked words that explain the evidence best. `under` speaks for
/// each word, `onward` for a run that passes on to the word after it.
pub(crate) fn runs(under: &[f32], onward: &[f32]) -> Vec<Range<usize>> {
    if under.is_empty() {
        return Vec::new();
    }
    let turn = number::TURN;
    let mut score = [0.0, under[0] - turn];
    let mut from = vec![[false, false]; under.len()];
    for i in 1..under.len() {
        let [off, on] = score;
        let ended = off < on - turn;
        let started = off - turn >= on + onward[i - 1];
        let stays = if started {
            off - turn
        } else {
            on + onward[i - 1]
        };
        score = [off.max(on - turn), stays + under[i]];
        from[i] = [ended, !started];
    }
    let mut marked = score[1] - turn > score[0];
    let mut found: Vec<Range<usize>> = Vec::new();
    for i in (0..under.len()).rev() {
        if marked {
            match found.last_mut() {
                Some(run) if run.start == i + 1 => run.start = i,
                _ => found.push(i..i + 1),
            }
        }
        marked = from[i][usize::from(marked)];
    }
    found.reverse();
    found
}

/// Joins runs that a short hole parts, if they are long enough together.
pub(crate) fn fill_holes(found: Vec<Range<usize>>) -> Vec<Range<usize>> {
    let mut joined: Vec<Range<usize>> = Vec::new();
    for run in found {
        let hole = joined.last().map(|last| run.start - last.end);
        match (joined.last_mut(), hole) {
            (Some(last), Some(hole))
                if hole <= number::HOLE && run.len() + last.len() >= number::AROUND_HOLE * hole =>
            {
                last.end = run.end;
            }
            _ => joined.push(run),
        }
    }
    joined
}
