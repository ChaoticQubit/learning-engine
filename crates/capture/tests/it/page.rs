use capture::{Corners, PageSpan, ReadLine, ReadWord};
use contract::Picture;

pub(crate) const WIDTH: u32 = 900;
pub(crate) const HEIGHT: u32 = 560;
/// The height of the small letters.
pub(crate) const LETTER: f32 = 14.0;
pub(crate) const LINES: usize = 9;
pub(crate) const WORDS: usize = 7;
const PITCH: f32 = 48.0;
const PAPER: u8 = 222;
const PRINT: u8 = 40;
const LEFT: f32 = 100.0;

/// A page of text blocks as a camera would see it, with what a reader of the
/// page would say of it.
pub(crate) struct Page {
    pub(crate) pixels: Vec<u8>,
    pub(crate) lines: Vec<ReadLine>,
    /// How far the middle of the page hangs below its edges.
    pub(crate) bend: f32,
}

impl Page {
    pub(crate) fn new() -> Self {
        Self::curved(0.0)
    }

    pub(crate) fn curved(bend: f32) -> Self {
        let paper = (0..WIDTH * HEIGHT).flat_map(|i| {
            let shade = PAPER - (mixed(i) % 5) as u8;
            [shade, shade, shade, 255]
        });
        let mut page = Self {
            pixels: paper.collect(),
            lines: Vec::new(),
            bend,
        };
        for line in 0..LINES {
            page.print_line(line);
        }
        page
    }

    pub(crate) fn picture(&self) -> Picture {
        Picture::new(WIDTH, HEIGHT, self.pixels.clone()).expect("the pixels fill the page")
    }

    /// Where the letters of a line stand at a column.
    pub(crate) fn baseline(&self, line: usize, x: f32) -> f32 {
        let across = x / WIDTH as f32 * std::f32::consts::PI;
        80.0 + line as f32 * PITCH + self.bend * across.sin()
    }

    /// The first and last column of a word.
    pub(crate) fn columns(&self, line: usize, word: usize) -> (f32, f32) {
        let mut left = LEFT;
        for before in 0..word {
            left += letters(line, before) as f32 * 11.0 - 3.0 + 11.0;
        }
        (left, left + letters(line, word) as f32 * 11.0 - 3.0)
    }

    /// The first and last column of some words of a line.
    pub(crate) fn span(&self, line: usize, [from, to]: [usize; 2]) -> [f32; 2] {
        [self.columns(line, from).0, self.columns(line, to).1]
    }

    pub(crate) fn paint(&mut self, x: f32, y: f32, shade: [u8; 3]) {
        let (x, y) = (x.round() as i64, y.round() as i64);
        if x >= 0 && y >= 0 && x < i64::from(WIDTH) && y < i64::from(HEIGHT) {
            let at = (y as usize * WIDTH as usize + x as usize) * 4;
            self.pixels[at..at + 3].copy_from_slice(&shade);
        }
    }

    fn print_line(&mut self, line: usize) {
        let words = (0..WORDS).map(|word| self.print_word(line, word)).collect();
        let (first, _) = self.columns(line, 0);
        let (_, last) = self.columns(line, WORDS - 1);
        let corners = self.corners(line, first, last);
        self.lines.push(ReadLine { corners, words });
    }

    fn print_word(&mut self, line: usize, word: usize) -> ReadWord {
        let (left, right) = self.columns(line, word);
        for letter in 0..letters(line, word) {
            let kind = mixed((line * 97 + word * 13 + letter) as u32);
            self.print_letter(line, left + letter as f32 * 11.0, kind);
        }
        ReadWord {
            corners: self.corners(line, left, right),
            page_words: PageSpan::one((line * WORDS + word) as u32),
        }
    }

    fn print_letter(&mut self, line: usize, left: f32, kind: u32) {
        for column in 0..8 {
            let x = left + column as f32;
            let base = self.baseline(line, x);
            let stem = !(2..=5).contains(&column);
            let tall = if column < 2 && kind % 4 == 0 {
                7.0
            } else {
                0.0
            };
            let printed = (0..(LETTER + tall) as u32).filter(|&up| {
                let bar = (LETTER - 2.0..LETTER).contains(&(up as f32));
                stem || bar || (up < 2 && kind % 3 == 0)
            });
            for up in printed {
                self.paint(x, base - up as f32, [PRINT; 3]);
            }
        }
    }

    fn corners(&self, line: usize, left: f32, right: f32) -> Corners {
        let top = |x: f32| [x, self.baseline(line, x) - 1.8 * LETTER];
        let bottom = |x: f32| [x, self.baseline(line, x) + 0.6 * LETTER];
        [top(left), top(right), bottom(right), bottom(left)]
    }
}

fn letters(line: usize, word: usize) -> usize {
    3 + mixed((line * 31 + word) as u32) as usize % 5
}

fn mixed(seed: u32) -> u32 {
    let sum = (seed ^ 0x811c_9dc5).wrapping_mul(0x0100_0193);
    sum ^ (sum >> 13)
}

/// How a line under words was drawn.
#[derive(Clone, Copy)]
pub(crate) struct Stroke {
    pub(crate) shade: [u8; 3],
    /// How far below the letters, in pixels.
    pub(crate) depth: f32,
    /// Every how many columns a few stay blank, 0 for none.
    pub(crate) broken: u32,
}

impl Stroke {
    pub(crate) const PENCIL: Self = Self {
        shade: [105; 3],
        depth: 6.0,
        broken: 0,
    };
}

/// Draws one stroke under the words `from` to `to` of a line.
pub(crate) fn underline(page: &mut Page, line: usize, span: [usize; 2], stroke: Stroke) {
    draw(page, line, page.span(line, span), stroke);
}

/// Draws one stroke between two columns, following the line of text.
pub(crate) fn draw(page: &mut Page, line: usize, [left, right]: [f32; 2], stroke: Stroke) {
    for column in left as u32..=right as u32 {
        if stroke.broken > 0 && column % stroke.broken < 3 {
            continue;
        }
        let y = page.baseline(line, column as f32) + stroke.depth;
        page.paint(column as f32, y, stroke.shade);
        page.paint(column as f32, y + 1.0, stroke.shade);
    }
}

/// Words of the page from one place of a line to another, as their numbers.
pub(crate) fn words(line: usize, [from, to]: [usize; 2]) -> std::ops::Range<u32> {
    (line * WORDS + from) as u32..(line * WORDS + to + 1) as u32
}

/// Draws a highlighter over some words, which takes its colour out of the
/// paper.
pub(crate) fn highlight(page: &mut Page, line: usize, span: [usize; 2], through: [f32; 3]) {
    let [left, right] = page.span(line, span);
    for x in left as u32 - 3..right as u32 + 3 {
        let base = page.baseline(line, x as f32);
        for y in (base - 1.7 * LETTER) as u32..(base + 0.5 * LETTER) as u32 {
            let at = (y as usize * WIDTH as usize + x as usize) * 4;
            let shade =
                std::array::from_fn(|c| (f32::from(page.pixels[at + c]) * through[c]) as u8);
            page.paint(x as f32, y as f32, shade);
        }
    }
}

/// Draws an upright stroke beside some lines, `left` pixels from the left edge
/// of the page, with bars at its ends that reach `bars` pixels to the right.
pub(crate) fn upright(page: &mut Page, lines: [usize; 2], left: f32, bars: f32) {
    let top = page.baseline(lines[0], left) - LETTER;
    let foot = page.baseline(lines[1], left);
    for y in top as u32..=foot as u32 {
        page.paint(left, y as f32, [105; 3]);
        page.paint(left + 1.0, y as f32, [105; 3]);
    }
    for x in 0..bars as u32 {
        for y in [top, top + 1.0, foot - 1.0, foot] {
            page.paint(left + x as f32, y, [105; 3]);
        }
    }
}
