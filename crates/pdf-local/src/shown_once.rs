use std::collections::HashMap;

use hayro::kurbo::Point;

use crate::letters::Letter;

/// How near a copy starts to the letter it repeats, in font sizes.
const REACH: f64 = 0.1;
/// The farthest a copy is looked for, in points, and the side of a cell.
const SIDE: f64 = 4.0;
/// The letters looked at in one cell, so that a crowded page stays fast.
const LOOKED_AT: usize = 64;

type Cell = (i64, i64);

/// The letters of a page, each kept once: a file may draw one again on itself to
/// make it bold or to give it a shadow.
#[derive(Default)]
pub(crate) struct ShownOnce {
    letters: Vec<Letter>,
    /// Where in `letters` those that start in a cell are.
    cells: HashMap<Cell, Vec<usize>>,
}

impl ShownOnce {
    pub(crate) fn add(&mut self, letter: Letter) {
        let reach = reach(&letter);
        let copy = near(letter.origin, reach).any(|at| {
            let kept = self.cells.get(&at).map_or(&[][..], Vec::as_slice);
            let mut latest = kept.iter().rev().take(LOOKED_AT);
            latest.any(|&old| repeats(&letter, &self.letters[old], reach))
        });
        if !copy {
            let here = (cell(letter.origin.x), cell(letter.origin.y));
            self.cells.entry(here).or_default().push(self.letters.len());
            self.letters.push(letter);
        }
    }

    pub(crate) fn into_letters(self) -> Vec<Letter> {
        self.letters
    }
}

fn cell(at: f64) -> i64 {
    (at / SIDE).floor() as i64
}

/// The cells that a letter within `reach` of `origin` can start in.
fn near(origin: Point, reach: f64) -> impl Iterator<Item = Cell> {
    let span = move |at: f64| cell(at - reach)..=cell(at + reach);
    span(origin.x).flat_map(move |x| span(origin.y).map(move |y| (x, y)))
}

/// How far from `letter` a copy of it may start. Narrow letters stand close to
/// each other, so this is also held to half their width.
fn reach(letter: &Letter) -> f64 {
    let reach = (REACH * letter.em).min(SIDE);
    if letter.advance > 0.0 {
        reach.min(letter.advance / 2.0)
    } else {
        reach
    }
}

/// Whether `new` lies on `old` and shows the same.
fn repeats(new: &Letter, old: &Letter, reach: f64) -> bool {
    let apart = new.origin - old.origin;
    new.text == old.text
        && apart.x.abs() < reach
        && apart.y.abs() < reach
        && (new.em - old.em).abs() < reach
        && new.along.dot(old.along) >= 0.9
}
