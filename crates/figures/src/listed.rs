use crate::captions::Caption;
use crate::lines::Line;

/// How far apart the entries of a list stand, in sizes of their letters.
const APART: f32 = 4.0;

/// Drops the entries of a list of figures: they end in dots and page numbers.
pub(crate) fn without_lists(mut found: Vec<Caption>, lines: &[Line]) -> Vec<Caption> {
    found.retain(|caption| !caption.text.contains("....") && !caption.text.contains(". . ."));
    let listed = found
        .iter()
        .filter(|caption| is_listed(caption, &found, lines))
        .count();
    if listed >= 2 && listed * 2 >= found.len() {
        found.clear();
    }
    found
}

fn is_listed(caption: &Caption, found: &[Caption], lines: &[Line]) -> bool {
    let ends = caption.text.rsplit(' ').next().is_some_and(is_page);
    let area = caption.area;
    let reach = APART * lines[caption.lines[0]].size;
    let next_to = |other: &Caption| {
        let gap = (other.area.top - area.bottom).max(area.top - other.area.bottom);
        gap > 0.0 && gap < reach
    };
    let ends_in_page = ends && found.iter().any(next_to);
    ends_in_page
        || lines.iter().any(|line| {
            let level = line.area.bottom > area.top && line.area.top < area.bottom;
            line.area.left > area.right && level && is_page(&line.text)
        })
}

fn is_page(word: &str) -> bool {
    !word.is_empty() && word.len() <= 4 && word.chars().all(|letter| letter.is_ascii_digit())
}
