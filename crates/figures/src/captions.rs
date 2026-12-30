use crate::area::Area;
use crate::blocks::Block;
use crate::limits::{MOST_CAPTION_LETTERS, MOST_CAPTIONS};
use crate::lines::Line;
use crate::listed;
use crate::text::cut;
use crate::words::{Kind, Start, start};

/// A caption, with the places in the list of lines that it is made of.
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    pub kind: Kind,
    pub label: String,
    pub text: String,
    pub area: Area,
    pub lines: Vec<usize>,
}

const MOST_LINES: usize = 14;

/// The captions of a page. `rules` are thin marks, which end a caption, and
/// `body` is the size of running text. `None` if there are too many.
pub fn captions(
    lines: &[Line],
    blocks: &[Block],
    rules: &[Area],
    body: f32,
) -> Option<Vec<Caption>> {
    let mut found = Vec::new();
    for block in blocks {
        for (place, &at) in block.lines.iter().enumerate() {
            let line = &lines[at];
            let Some(begun) = start(&line.text) else {
                continue;
            };
            let flowing = place > 0 && flows(&lines[block.lines[place - 1]], block, line);
            let alone = block.lines.len() - place <= 3 || (line.size - body).abs() > 0.05 * body;
            let closed = begun.closed || begun.rest.is_empty();
            if flowing || !(closed || alone) {
                continue;
            }
            found.push(whole(lines, &block.lines[place..], rules, begun));
            if found.len() > MOST_CAPTIONS {
                return None;
            }
        }
    }
    Some(listed::without_lists(found, lines))
}

/// Whether the text runs on from `before` into `line`.
fn flows(before: &Line, block: &Block, line: &Line) -> bool {
    let full = before.area.width() >= 0.85 * block.area.width();
    let ended = before.text.ends_with(['.', ':', '?', '!']);
    let same = (before.size - line.size).abs() < 0.05 * line.size;
    same && full && !ended
}

/// The caption that begins at the first of `at` and goes on through the rest.
fn whole(lines: &[Line], at: &[usize], rules: &[Area], begun: Start) -> Caption {
    let first = &lines[at[0]];
    let mut caption = Caption {
        kind: begun.kind,
        label: begun.label,
        text: first.text.clone(),
        area: first.area,
        lines: vec![at[0]],
    };
    if begun.rest.len() < 3
        && let Some(other) = beside(lines, &caption.area, first.size)
    {
        take(&mut caption, lines, other);
    }
    for &next in at.iter().skip(1).take(MOST_LINES - 1) {
        let line = &lines[next];
        let next_caption = start(&line.text).is_some_and(|start| start.closed);
        if next_caption || ruled_off(&caption.area, line, rules) {
            break;
        }
        take(&mut caption, lines, next);
    }
    cut(&mut caption.text, MOST_CAPTION_LETTERS);
    caption
}

fn take(caption: &mut Caption, lines: &[Line], at: usize) {
    caption.lines.push(at);
    caption.area = caption.area.union(lines[at].area);
    if caption.text.len() <= 4 * MOST_CAPTION_LETTERS {
        caption.text.push(' ');
        caption.text.push_str(&lines[at].text);
    }
}

/// The line that goes on at the right of a number that stands alone.
fn beside(lines: &[Line], area: &Area, size: f32) -> Option<usize> {
    lines.iter().position(|line| {
        let gap = line.area.left - area.right;
        let level = (line.area.bottom - area.bottom).abs() < 0.4 * size;
        level && gap > 0.0 && gap < 5.0 * size && line.along.0 > 0.95
    })
}

fn ruled_off(above: &Area, line: &Line, rules: &[Area]) -> bool {
    rules.iter().any(|rule| {
        let middle = rule.middle().1;
        let between = middle > above.bottom - 1.0 && middle < line.area.top + 1.0;
        between && rule.shared(&line.area) > 0.3 * line.area.width()
    })
}
