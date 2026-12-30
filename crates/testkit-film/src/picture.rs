use contract::{Colour, Grey, Picture};

use super::Shot;
use super::layout::{self, HEIGHT, LETTER, LINES, WIDTH, WORDS};

const PENCIL: u8 = 70;
const PRINT: u8 = 40;

/// The shade of the paper says which page lies there, so the reader can tell.
pub(super) fn paper(shot: &Shot) -> u8 {
    if shot.blank {
        return 250;
    }
    180 + (shot.page % 20) as u8 * 3
}

struct Canvas(Vec<u8>);

impl Canvas {
    fn fill(&mut self, across: (u32, u32), down: (u32, u32), shade: u8) {
        for y in down.0..down.1.min(HEIGHT) {
            for x in across.0..across.1.min(WIDTH) {
                let at = (y * WIDTH + x) as usize * 4;
                self.0[at..at + 3].copy_from_slice(&[shade; 3]);
            }
        }
    }

    fn letter(&mut self, left: u32, base: u32, kind: u32) {
        let dots = (0..8).flat_map(|column| (0..LETTER).map(move |row| (column, row)));
        let inked = dots.filter(|&(column, row)| {
            let stem = !(2..=5).contains(&column);
            stem || layout::mixed(kind + column * 17 + row / 3).is_multiple_of(3)
        });
        for (column, row) in inked {
            let (x, y) = (left + column, base - LETTER + row);
            self.fill((x, x + 1), (y, y + 1), PRINT);
        }
    }

    fn print(&mut self, page: u32, line: u32, number: u32) {
        let (left, _) = layout::columns(page, line, number);
        for (at, sign) in (0..).zip(layout::word(page, line, number).bytes()) {
            let kind = u32::from(sign) * 131;
            let left = left + at * layout::ADVANCE;
            self.letter(left, layout::baseline(line), kind);
        }
    }

    fn pencil(&mut self, shot: &Shot) {
        for &[line, from, to] in &shot.underlines {
            let (left, _) = layout::columns(shot.page, line, from);
            let (_, right) = layout::columns(shot.page, line, to);
            let base = layout::baseline(line);
            self.fill((left, right), (base + 4, base + 6), PENCIL);
        }
        if let Some([from, to]) = shot.margin {
            let top = layout::baseline(from) - LETTER;
            let bottom = layout::baseline(to) + 4;
            let left = layout::LEFT - 30;
            self.fill((left, left + 3), (top, bottom), PENCIL);
        }
    }
}

pub(super) fn still(shot: &Shot) -> Picture<Colour> {
    let shade = paper(shot);
    let blank = [shade, shade, shade, 255];
    let mut canvas = Canvas(blank.repeat((WIDTH * HEIGHT) as usize));
    if !shot.blank {
        for line in 0..LINES {
            (0..WORDS).for_each(|word| canvas.print(shot.page, line, word));
        }
        canvas.pencil(shot);
    }
    Picture::new(WIDTH, HEIGHT, canvas.0).expect("the pixels fill the picture")
}

/// The still at half the size and grey, as frames of a video are asked for.
pub(super) fn frame(still: &Picture<Colour>) -> Picture<Grey> {
    let (width, height) = (WIDTH / 2, HEIGHT / 2);
    let pixels = still.pixels();
    let at = |x: u32, y: u32| pixels[(y * 2 * WIDTH + x * 2) as usize * 4];
    let grey = (0..height).flat_map(|y| (0..width).map(move |x| at(x, y)));
    Picture::new(width, height, grey.collect()).expect("the pixels fill the frame")
}

/// A frame while a page is turned: nothing in it stays where it was.
pub(super) fn turning(number: u32) -> Picture<Grey> {
    let (width, height) = (WIDTH / 2, HEIGHT / 2);
    let shade = |x: u32, y: u32| layout::mixed(number * 65_537 + (y / 9) * 101 + x / 9) as u8;
    let grey = (0..height).flat_map(|y| (0..width).map(move |x| shade(x, y)));
    Picture::new(width, height, grey.collect()).expect("the pixels fill the frame")
}
