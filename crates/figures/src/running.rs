use crate::area::Area;
use crate::blocks::Block;
use crate::lines::Line;

/// The lines of the page that are running text, and those that may label a
/// drawing. Captions and headings are neither.
pub(crate) fn text_of(
    lines: &[Line],
    blocks: &[Block],
    captioned: &[bool],
    body: f32,
) -> (Vec<Area>, Vec<Area>) {
    let numbers: Vec<&Line> = lines.iter().filter(|line| is_section(line, body)).collect();
    let mut running = Vec::new();
    let mut labels = Vec::new();
    for block in blocks {
        let free = block.lines.iter().filter(|&&at| !captioned[at]);
        let left: Vec<&Line> = free.map(|&at| &lines[at]).collect();
        if left.is_empty() {
            continue;
        }
        if is_running(&left, block, body) {
            running.extend(left.iter().map(|line| line.area));
        } else {
            let labelling = left.iter().filter(|line| !is_heading(line, &numbers, body));
            labels.extend(labelling.map(|line| line.area));
        }
    }
    let upright = lines.iter().filter(|line| line.along.0 <= 0.95);
    labels.extend(upright.map(|line| line.area));
    labels.sort_by(|a, b| a.top.total_cmp(&b.top).then(a.left.total_cmp(&b.left)));
    (running, labels)
}

/// A paragraph of the text, and not a label, a heading or a cell of a table.
fn is_running(left: &[&Line], block: &Block, body: f32) -> bool {
    let words: u32 = left.iter().map(|line| line.words).sum();
    let letters: usize = left.iter().map(|line| line.text.chars().count()).sum();
    let per_line = words as f32 / left.len() as f32;
    let long = letters as f32 / left.len() as f32;
    let sized = block.size >= 0.88 * body && block.size <= 1.25 * body;
    let single = left.len() == 1 && words >= 8 && long >= 50.0;
    sized && (single || (left.len() >= 2 && per_line >= 4.0 && long >= 24.0))
}

/// A line that is the number of a section and nothing else, like `3.2`.
fn is_section(line: &Line, body: f32) -> bool {
    let number = line.text.trim_end_matches('.');
    let digits = |part: &str| !part.is_empty() && part.chars().all(|one| one.is_ascii_digit());
    let dotted = number.contains('.') && number.split('.').all(digits);
    dotted && line.size >= 0.9 * body
}

/// Whether the number of a section stands before the line at a tab's distance.
fn follows(line: &Line, number: &Line) -> bool {
    let level = (line.origin.1 - number.origin.1).abs() < 2.0;
    let gap = line.area.left - number.area.right;
    level && gap > 0.0 && gap < 5.0 * line.size
}

/// The heading of a section or its number: `3.2` before it, in the same line
/// or a tab away, or letters larger than the text.
fn is_heading(line: &Line, numbers: &[&Line], body: f32) -> bool {
    let first = line.text.split(' ').next().unwrap_or_default();
    let worded = line.text.chars().filter(|one| one.is_alphabetic()).count() >= 4;
    let numbered = first.contains('.')
        && first
            .trim_end_matches('.')
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|one| one.is_ascii_digit()));
    let own = (numbered && line.size >= 0.9 * body) || line.size > 1.3 * body;
    let set_off = || numbers.iter().any(|number| follows(line, number));
    let lone = || is_section(line, body);
    (worded && (own || set_off())) || lone()
}
