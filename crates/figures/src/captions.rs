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

/// What captions are looked for in.
struct Sheet<'a> {
    lines: &'a [Line],
    blocks: &'a [Block],
    rules: &'a [Area],
    body: f32,
}

/// The captions of a page. `rules` are thin marks, which end a caption, and
/// `body` is the size of running text. `None` if there are too many.
pub fn captions(
    lines: &[Line],
    blocks: &[Block],
    rules: &[Area],
    body: f32,
) -> Option<Vec<Caption>> {
    let sheet = Sheet {
        lines,
        blocks,
        rules,
        body,
    };
    let mut found = Vec::new();
    for block in blocks {
        for place in 0..block.lines.len() {
            let Some(begun) = opens(&sheet, block, place) else {
                continue;
            };
            found.push(whole(&sheet, block, place, begun));
            if found.len() > MOST_CAPTIONS {
                return None;
            }
        }
    }
    Some(listed::without_lists(found, lines))
}

/// The caption that begins at this line of the block.
fn opens(sheet: &Sheet<'_>, block: &Block, place: usize) -> Option<Start> {
    let line = &sheet.lines[block.lines[place]];
    let begun = start(&line.text)?;
    let flowing = place > 0 && flows(&sheet.lines[block.lines[place - 1]], block, line);
    let other_size = (line.size - sheet.body).abs() > 0.05 * sheet.body;
    let alone = block.lines.len() - place <= 3 || other_size;
    let closed = begun.closed || begun.rest.is_empty();
    (!flowing && (closed || alone)).then_some(begun)
}

/// Whether the text runs on from `before` into `line`.
fn flows(before: &Line, block: &Block, line: &Line) -> bool {
    let full = before.area.width() >= 0.85 * block.area.width();
    let ended = before.text.ends_with(['.', ':', '?', '!']);
    let same = (before.size - line.size).abs() < 0.05 * line.size;
    same && full && !ended
}

/// The caption that begins at this line of the block and goes on through the
/// rest, or through the block at its right if its number stands alone.
fn whole(sheet: &Sheet<'_>, block: &Block, place: usize, begun: Start) -> Caption {
    let lines = sheet.lines;
    let first = &lines[block.lines[place]];
    let mut rest = (block, place + 1);
    let mut caption = Caption {
        kind: begun.kind,
        label: begun.label,
        text: first.text.clone(),
        area: first.area,
        lines: vec![block.lines[place]],
    };
    if begun.rest.len() < 3
        && let Some(other) = beside(lines, &caption.area, first.size)
    {
        take(&mut caption, lines, other);
        if rest.1 == block.lines.len() {
            rest = below(sheet.blocks, other).unwrap_or(rest);
        }
    }
    let (block, from) = rest;
    for next in (from..block.lines.len()).take(MOST_LINES - 1) {
        let line = &lines[block.lines[next]];
        let closed = start(&line.text).is_some_and(|start| start.closed);
        let another = closed || opens(sheet, block, next).is_some();
        if another || ruled_off(&caption.area, line, sheet.rules) {
            break;
        }
        take(&mut caption, lines, block.lines[next]);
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

/// The block that `line` stands in and the place behind it.
fn below(blocks: &[Block], line: usize) -> Option<(&Block, usize)> {
    blocks.iter().find_map(|block| {
        let place = block.lines.iter().position(|&at| at == line)?;
        Some((block, place + 1))
    })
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
