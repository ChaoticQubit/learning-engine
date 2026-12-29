use contract::Picture;

use super::quantile::middle;

/// Across and down, in pixels of a picture.
pub type Point = [f32; 2];

/// Top left, top right, bottom right and bottom left of what was read.
pub type Corners = [Point; 4];

/// A word as it was read in a picture.
#[derive(Clone, Copy, Debug)]
pub struct ReadWord {
    pub corners: Corners,
    /// Which word of the page it is, counted from 0, if it is one.
    pub page_word: Option<u32>,
}

/// The words that were read as one line, left to right.
#[derive(Clone, Debug)]
pub struct ReadLine {
    pub corners: Corners,
    pub words: Vec<ReadWord>,
}

/// One picture of a page together with what was read in it.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub picture: &'a Picture,
    pub lines: &'a [ReadLine],
}

/// What is known of the page beyond what one picture shows.
#[derive(Clone, Copy, Debug)]
pub struct PageWords<'a> {
    /// How many words the page has.
    pub count: u32,
    /// The words of running heads and page numbers, which are never marks.
    pub furniture: &'a [u32],
}

/// The usual height of a line box, from the lines of more than two words.
pub(crate) fn letter_of(lines: &[ReadLine]) -> f32 {
    let sides = lines
        .iter()
        .filter(|line| line.words.len() > 2)
        .map(|line| {
            let [a, b, c, d] = line.corners;
            let left = (d[0] - a[0]).hypot(d[1] - a[1]);
            let right = (c[0] - b[0]).hypot(c[1] - b[1]);
            (left + right) * 0.5
        });
    middle(sides.collect())
}
