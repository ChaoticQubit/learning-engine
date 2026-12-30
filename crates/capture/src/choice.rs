use std::cmp::Ordering;
use std::time::Duration;

use crate::marks::limit;

/// Of the most matched words, the share in parts of a hundred that a moment
/// needs to be taken for its sharpness.
const GOOD: u64 = 96;

/// One moment of a video as a page was seen in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sighting {
    pub at: Duration,
    /// How many words of the page were read in it.
    pub matched: u32,
    pub sharpness: f64,
}

/// The moments that stand for a page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// Places in the list that was given, best first, at most as many as
    /// [`find_marks`](crate::find_marks) takes.
    pub frames: Vec<usize>,
    /// How many of them read nearly as many words as the best one.
    pub good: usize,
}

/// Which of the moments that show one page to take. First come those with
/// nearly the most matched words, the sharpest first, then the others by
/// matched words.
pub fn choose_frames(of_page: &[Sighting]) -> Choice {
    let most = of_page.iter().map(|one| one.matched).max().unwrap_or(0);
    let good = |one: &Sighting| u64::from(one.matched) * 100 >= u64::from(most) * GOOD;
    let mut frames: Vec<usize> = (0..of_page.len())
        .filter(|&i| of_page[i].matched > 0)
        .collect();
    frames.sort_by(|&a, &b| {
        let (a, b) = (&of_page[a], &of_page[b]);
        let by_words = match good(a) && good(b) {
            true => Ordering::Equal,
            false => b.matched.cmp(&a.matched),
        };
        good(b)
            .cmp(&good(a))
            .then(by_words)
            .then(b.sharpness.total_cmp(&a.sharpness))
            .then(a.at.cmp(&b.at))
    });
    frames.truncate(limit::FRAMES);
    let good = frames.iter().filter(|&&i| good(&of_page[i])).count();
    Choice { frames, good }
}
