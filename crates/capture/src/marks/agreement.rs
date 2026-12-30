use super::mark::MarkKind;
use super::numbers::agreement as number;
use super::words::{Run, Words};

/// The runs that enough frames show, one for those that are alike.
pub(crate) fn agreed(frames: &[&[Run]]) -> Vec<Run> {
    let need = number::FRAMES.min(frames.len());
    let shows = |runs: &&[Run], word: u32| runs.iter().any(|run| run.0.contains(word));
    let enough = |word: &u32| frames.iter().filter(|runs| shows(runs, *word)).count() >= need;
    let mut united: Vec<Run> = Vec::new();
    for (words, sure) in frames.iter().flat_map(|runs| runs.iter()) {
        let kept = Words::of(words.numbers().filter(enough));
        if kept.count() == 0 {
            continue;
        }
        match united.iter_mut().find(|other| alike(&other.0, &kept)) {
            Some(other) => {
                other.0 = other.0.union(&kept);
                other.1 = other.1.max(*sure);
            }
            None => united.push((kept, *sure)),
        }
    }
    united
}

/// Whether two frames show the same mark: they share half of the longer one.
fn alike(a: &Words, b: &Words) -> bool {
    2 * a.shared(b) >= a.count().max(b.count())
}

/// All marks of a page in reading order. An underline that shares half of the
/// words of a highlight is the same mark, and joins all it does so with.
pub(crate) fn combine(
    underlines: Vec<Run>,
    mut highlights: Vec<Run>,
    margin_lines: Vec<Run>,
) -> Vec<(MarkKind, Words, f32)> {
    let mut all = Vec::new();
    for (words, sure) in underlines {
        let (joined, apart): (Vec<Run>, Vec<Run>) =
            highlights.into_iter().partition(|h| same(&h.0, &words));
        highlights = apart;
        let one = joined
            .into_iter()
            .reduce(|one, next| (one.0.union(&next.0), one.1.max(next.1)));
        match one {
            Some((lit, sure)) => highlights.push((lit.union(&words), sure)),
            None => all.push((MarkKind::Underline, words, sure)),
        }
    }
    let highlights = highlights.into_iter();
    all.extend(highlights.map(|(words, sure)| (MarkKind::Highlight, words, sure)));
    let margin_lines = margin_lines.into_iter();
    all.extend(margin_lines.map(|(words, sure)| (MarkKind::MarginLine, words, sure)));
    all.sort_by_key(|mark| mark.1.first());
    all
}

fn same(a: &Words, b: &Words) -> bool {
    2 * a.shared(b) >= a.count().min(b.count())
}
