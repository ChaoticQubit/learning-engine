use std::collections::HashMap;

use gateway_pdf::Mark;

use crate::area::Area;
use crate::lines::Line;

/// On how many pages a thing at one place must stand to be furniture.
const REPEATS: u32 = 3;
const KEY_LETTERS: usize = 80;

pub(crate) type LineKey = (String, i32);
pub(crate) type Place = [i32; 4];

/// What holds for the whole book.
pub(crate) struct Book {
    /// The size of running text.
    pub(crate) body: f32,
    pub(crate) repeated_lines: HashMap<LineKey, u32>,
    pub(crate) repeated_marks: HashMap<Place, u32>,
}

impl Book {
    /// A book of which only the size of its text is known.
    pub(crate) fn plain(body: f32) -> Self {
        Self {
            body,
            repeated_lines: HashMap::new(),
            repeated_marks: HashMap::new(),
        }
    }

    /// A running head or a page number.
    pub(crate) fn is_furniture(&self, line: &Line, page: (f32, f32)) -> bool {
        let repeated = || {
            let seen = self.repeated_lines.get(&line_key(line));
            seen.is_some_and(|&count| count >= REPEATS)
        };
        let number = || line.text.chars().all(|letter| letter.is_ascii_digit());
        near_edge(&line.area, page) && (repeated() || number())
    }

    /// A rule or a logo that many pages carry at their edge.
    pub(crate) fn is_decoration(&self, mark: &Mark, page: (f32, f32)) -> bool {
        let area = Area::of(&mark.frame);
        let seen = self.repeated_marks.get(&place(&area));
        near_edge(&area, page) && seen.is_some_and(|&count| count >= REPEATS)
    }
}

pub(crate) fn near_edge(area: &Area, (width, height): (f32, f32)) -> bool {
    let part = 0.09;
    area.bottom < part * height
        || area.top > (1.0 - part) * height
        || area.right < 0.06 * width
        || area.left > 0.94 * width
}

pub(crate) fn line_key(line: &Line) -> LineKey {
    let letters = line.text.chars().filter(|letter| letter.is_alphabetic());
    let text = letters.take(KEY_LETTERS).collect();
    (text, (line.area.top / 6.0).round() as i32)
}

pub(crate) fn place(area: &Area) -> Place {
    let round = |side: f32| (side / 2.0).round() as i32;
    [area.left, area.top, area.right, area.bottom].map(round)
}
