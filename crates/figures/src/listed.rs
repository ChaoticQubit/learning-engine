use crate::captions::Caption;
use crate::lines::Line;

/// Drops the entries of a list of figures: they end in dots and page numbers.
pub(crate) fn without_lists(mut found: Vec<Caption>, lines: &[Line]) -> Vec<Caption> {
    found.retain(|caption| !caption.text.contains("....") && !caption.text.contains(". . ."));
    let listed = found
        .iter()
        .filter(|caption| is_listed(caption, lines))
        .count();
    if listed >= 2 && listed * 2 >= found.len() {
        found.clear();
    }
    found
}

fn is_listed(caption: &Caption, lines: &[Line]) -> bool {
    let ends = caption.text.rsplit(' ').next().is_some_and(is_page);
    let area = caption.area;
    ends || lines.iter().any(|line| {
        let level = line.area.bottom > area.top && line.area.top < area.bottom;
        line.area.left > area.right && level && is_page(&line.text)
    })
}

fn is_page(word: &str) -> bool {
    !word.is_empty() && word.len() <= 4 && word.chars().all(|letter| letter.is_ascii_digit())
}
