use gateway_pdf::{Baseline, Letter};

use crate::area::Area;
use crate::words::start;

/// Words on one baseline without a wide gap between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub area: Area,
    /// The size of its largest letter.
    pub size: f32,
    /// The direction of writing, of length 1.
    pub along: (f32, f32),
    pub words: u32,
    pub(crate) origin: (f32, f32),
    pub(crate) end: (f32, f32),
}

const CELL_GAP: f32 = 1.3;
const LOOKED_BACK: usize = 12;

/// The lines of a page, joined in the order the letters come and then once
/// more from left to right, because a caption is often written in pieces.
pub fn lines(letters: &[Letter]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut spaced = false;
    for letter in letters {
        if letter.text == " " {
            spaced = true;
            continue;
        }
        let followed = lines
            .last_mut()
            .and_then(|line| follows(line, letter).map(|gap| (line, gap)));
        let unread = letter.text.is_empty();
        match followed {
            Some((line, gap)) => {
                spaced |= parts(gap, line.size.max(letter.size));
                if unread {
                    line.end = end_of(&letter.baseline);
                    continue;
                }
                add(line, letter, spaced);
            }
            None if unread => continue,
            None => lines.push(begun(letter)),
        }
        spaced = false;
    }
    rejoined(lines)
}

fn end_of(baseline: &Baseline) -> (f32, f32) {
    let Baseline {
        start,
        along,
        advance,
    } = *baseline;
    (start.0 + along.0 * advance, start.1 + along.1 * advance)
}

fn begun(letter: &Letter) -> Line {
    Line {
        text: letter.text.clone(),
        area: Area::of(&letter.frame),
        size: letter.size,
        along: letter.baseline.along,
        words: 1,
        origin: letter.baseline.start,
        end: end_of(&letter.baseline),
    }
}

fn add(line: &mut Line, letter: &Letter, parted: bool) {
    if parted {
        line.text.push(' ');
        line.words += 1;
    }
    line.text.push_str(&letter.text);
    line.area = line.area.union(Area::of(&letter.frame));
    line.end = end_of(&letter.baseline);
    line.size = line.size.max(letter.size);
}

/// How far `to` lies ahead of the end of the line and how far beside it.
fn step(line: &Line, to: (f32, f32)) -> (f32, f32) {
    let (across, down) = (to.0 - line.end.0, to.1 - line.end.1);
    let ahead = across * line.along.0 + down * line.along.1;
    let aside = (across * line.along.1 - down * line.along.0).abs();
    (ahead, aside)
}

fn same_way(one: (f32, f32), other: (f32, f32)) -> bool {
    one.0 * other.0 + one.1 * other.1 >= 0.95
}

/// Whether a gap between two letters of this size stands between two words.
fn parts(gap: f32, size: f32) -> bool {
    gap > 0.15 * size
}

fn follows(line: &Line, letter: &Letter) -> Option<f32> {
    let size = line.size.max(letter.size);
    let (ahead, aside) = step(line, letter.baseline.start);
    let near = aside <= 0.5 * size && ahead > -0.6 * size && ahead < CELL_GAP * size;
    (near && same_way(line.along, letter.baseline.along)).then_some(ahead)
}

fn rejoined(mut lines: Vec<Line>) -> Vec<Line> {
    lines.sort_by(|a, b| {
        let down = |line: &Line| (line.origin.1 / 2.0).round();
        down(a)
            .total_cmp(&down(b))
            .then(a.area.left.total_cmp(&b.area.left))
    });
    let mut out: Vec<Line> = Vec::new();
    for line in lines {
        let opens = start(&line.text).is_some();
        let before = out.iter_mut().rev().take(LOOKED_BACK);
        let joined = before
            .filter(|_| !opens)
            .find_map(|last| continues(last, &line).map(|gap| (last, gap)));
        match joined {
            Some((last, gap)) => merge(last, line, gap),
            None => out.push(line),
        }
    }
    out
}

/// The gap between two pieces of one line.
fn continues(last: &Line, line: &Line) -> Option<f32> {
    let size = last.size.max(line.size);
    let (ahead, aside) = step(last, line.origin);
    let phrases = last.words >= 3 && line.words >= 3;
    let near = aside <= 0.25 * size && (-0.3 * size..0.5 * size).contains(&ahead);
    (!phrases && near && same_way(last.along, line.along)).then_some(ahead)
}

fn merge(last: &mut Line, line: Line, gap: f32) {
    if parts(gap, last.size.max(line.size)) {
        last.text.push(' ');
    } else {
        last.words -= 1;
    }
    last.text.push_str(&line.text);
    last.area = last.area.union(line.area);
    last.size = last.size.max(line.size);
    last.end = line.end;
    last.words += line.words;
}
