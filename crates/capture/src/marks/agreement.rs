use std::ops::Range;

use super::mark::MarkKind;
use super::numbers::agreement as number;
use super::underline::Run;

/// The runs that enough frames show, one for those that share words.
pub(crate) fn agreed(frames: &[&[Run]]) -> Vec<Run> {
    let need = number::FRAMES.min(frames.len());
    let shows = |runs: &&[Run], word: u32| runs.iter().any(|run| run.0.contains(&word));
    let enough = |word: u32| frames.iter().filter(|runs| shows(runs, word)).count() >= need;
    let mut kept: Vec<Run> = frames
        .iter()
        .flat_map(|runs| runs.iter())
        .flat_map(|(words, sure)| parts(words, enough).into_iter().map(|p| (p, *sure)))
        .collect();
    kept.sort_by_key(|run| run.0.start);
    unite(kept)
}

/// The unbroken stretches of a range whose words hold.
fn parts(words: &Range<u32>, holds: impl Fn(u32) -> bool) -> Vec<Range<u32>> {
    let mut found: Vec<Range<u32>> = Vec::new();
    for word in words.clone().filter(|&word| holds(word)) {
        match found.last_mut() {
            Some(last) if last.end == word => last.end = word + 1,
            _ => found.push(word..word + 1),
        }
    }
    found
}

fn unite(sorted: Vec<Run>) -> Vec<Run> {
    let mut united: Vec<Run> = Vec::new();
    for (words, sure) in sorted {
        match united.last_mut() {
            Some(last) if words.start < last.0.end => {
                last.0.end = last.0.end.max(words.end);
                last.1 = last.1.max(sure);
            }
            _ => united.push((words, sure)),
        }
    }
    united
}

/// All marks of a page in reading order. An underline that shares half of the
/// words of a highlight is the same mark, and joins all it does so with.
pub(crate) fn combine(
    underlines: Vec<Run>,
    mut highlights: Vec<Run>,
) -> Vec<(MarkKind, Range<u32>, f32)> {
    let mut alone = Vec::new();
    for (words, sure) in underlines {
        let (joined, apart): (Vec<Run>, Vec<Run>) =
            highlights.into_iter().partition(|h| same(&h.0, &words));
        highlights = apart;
        let one = joined.into_iter().reduce(|one, next| {
            let whole = one.0.start.min(next.0.start)..one.0.end.max(next.0.end);
            (whole, one.1.max(next.1))
        });
        match one {
            Some((lit, sure)) => {
                highlights.push((lit.start.min(words.start)..lit.end.max(words.end), sure));
            }
            None => alone.push((MarkKind::Underline, words, sure)),
        }
    }
    let highlights = highlights.into_iter();
    alone.extend(highlights.map(|(words, sure)| (MarkKind::Highlight, words, sure)));
    alone.sort_by_key(|mark| mark.1.start);
    alone
}

fn same(a: &Range<u32>, b: &Range<u32>) -> bool {
    let shared = a.end.min(b.end).saturating_sub(a.start.max(b.start));
    2 * shared >= (a.end - a.start).min(b.end - b.start)
}
