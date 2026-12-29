use contract::{Colour, Grey, Picture, PictureError};

use crate::font::inked;

/// The side of one block of a letter, in pixels.
pub(crate) const BLOCK: u32 = 6;
pub(crate) const WIDTH: u32 = 1_400;
pub(crate) const HEIGHT: u32 = 700;
pub(crate) const PAPER: u8 = 250;
const INK: u8 = 20;
const ADVANCE: u32 = 6 * BLOCK;

pub(crate) struct Page(Vec<u8>);

impl Page {
    pub(crate) fn blank() -> Self {
        Self(vec![PAPER; (WIDTH * HEIGHT) as usize])
    }

    /// Writes `text` with the top left of its first letter at `from`.
    pub(crate) fn write(mut self, text: &str, from: (u32, u32)) -> Self {
        for (at, letter) in text.chars().enumerate() {
            let left = from.0 + at as u32 * ADVANCE;
            self.stamp(letter, (left, from.1));
        }
        self
    }

    fn stamp(&mut self, letter: char, (left, top): (u32, u32)) {
        let dots = (0..7 * BLOCK).flat_map(|y| (0..5 * BLOCK).map(move |x| (x, y)));
        for (x, y) in dots.filter(|&(x, y)| covered(letter, x, y)) {
            self.0[((top + y) * WIDTH + left + x) as usize] = INK;
        }
    }

    /// Turns the page clockwise about its middle.
    pub(crate) fn turned(self, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let middle = (WIDTH as f32 / 2.0, HEIGHT as f32 / 2.0);
        let from = |at: u32| {
            let x = (at % WIDTH) as f32 - middle.0;
            let y = (at / WIDTH) as f32 - middle.1;
            let source = (x * cos + y * sin + middle.0, y * cos - x * sin + middle.1);
            self.at(source.0.round(), source.1.round())
        };
        Self((0..WIDTH * HEIGHT).map(from).collect())
    }

    fn at(&self, x: f32, y: f32) -> u8 {
        let inside = (0.0..WIDTH as f32).contains(&x) && (0.0..HEIGHT as f32).contains(&y);
        match inside {
            true => self.0[(y as u32 * WIDTH + x as u32) as usize],
            false => PAPER,
        }
    }

    pub(crate) fn grey(&self) -> Result<Picture<Grey>, PictureError> {
        Picture::new(WIDTH, HEIGHT, self.0.clone())
    }

    /// Blue ink on yellow paper.
    pub(crate) fn colour(&self) -> Result<Picture<Colour>, PictureError> {
        let paint = |&grey: &u8| match grey < 128 {
            true => [20, 30, 160, 255],
            false => [250, 240, 180, 255],
        };
        Picture::new(WIDTH, HEIGHT, self.0.iter().flat_map(paint).collect())
    }
}

/// Whether the pixel at `x` and `y` of a letter is inked. The blocks are
/// blended into each other, so that a slope is a line and not a stair.
fn covered(letter: char, x: u32, y: u32) -> bool {
    let along = |at: u32| (at as f32 + 0.5) / BLOCK as f32 - 0.5;
    let (column, row) = (along(x), along(y));
    let share = |near: f32, at: f32| 1.0 - (at - near).abs();
    let mut ink = 0.0;
    for near in [column.floor(), column.floor() + 1.0] {
        for under in [row.floor(), row.floor() + 1.0] {
            let block = near >= 0.0 && under >= 0.0 && inked(letter, near as u32, under as u32);
            ink += f32::from(block) * share(near, column) * share(under, row);
        }
    }
    ink >= 0.45
}

/// Grey dots with no order, the same on every run.
pub(crate) fn noise() -> Result<Picture<Grey>, PictureError> {
    let mut seed = 1_u32;
    let dot = |_| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    Picture::new(WIDTH, HEIGHT, (0..WIDTH * HEIGHT).map(dot).collect())
}
