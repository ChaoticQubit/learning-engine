use contract::PageWord;

use crate::selection::Point;

/// Words that share a height on the page, as far as their boxes reach.
struct Line {
    first: usize,
    last: usize,
    /// The left edge of the last word.
    newest: f64,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Line {
    fn new(index: usize, word: &PageWord) -> Self {
        let place = word.place;
        Self {
            first: index,
            last: index,
            newest: place.left(),
            left: place.left(),
            top: place.top(),
            right: place.right(),
            bottom: place.bottom(),
        }
    }

    /// Whether `word`, the next one in reading order, stands on this line: it
    /// goes on to the right, and the middle of one is at the height of the
    /// other. The ink of rows set close together overlaps by less.
    fn takes(&self, word: &PageWord) -> bool {
        let place = word.place;
        let middle = f64::midpoint(place.top(), place.bottom());
        let own = f64::midpoint(self.top, self.bottom);
        let level = gap(middle, self.top, self.bottom) == 0.0
            || gap(own, place.top(), place.bottom()) == 0.0;
        level && place.left() > self.newest
    }

    fn add(&mut self, index: usize, word: &PageWord) {
        self.last = index;
        self.newest = word.place.left();
        self.top = self.top.min(word.place.top());
        self.right = self.right.max(word.place.right());
        self.bottom = self.bottom.max(word.place.bottom());
    }

    fn gaps(&self, at: Point) -> (f64, f64) {
        (
            gap(at.y, self.top, self.bottom),
            gap(at.x, self.left, self.right),
        )
    }
}

/// The word at `at`: the closest line first, then the closest word across it.
/// The flag says whether `at` is on the word, at the height of its line.
pub(crate) fn nearest(words: &[PageWord], at: Point) -> Option<(usize, bool)> {
    let lines = lines(words);
    let line = lines.iter().min_by(|a, b| order(a.gaps(at), b.gaps(at)))?;
    let across = |index: usize| {
        let place = words[index].place;
        gap(at.x, place.left(), place.right())
    };
    let index = (line.first..=line.last).min_by(|a, b| across(*a).total_cmp(&across(*b)))?;
    Some((index, line.gaps(at).0 == 0.0 && across(index) == 0.0))
}

fn lines(words: &[PageWord]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for (index, word) in words.iter().enumerate() {
        match lines.last_mut() {
            Some(line) if line.takes(word) => line.add(index, word),
            _ => lines.push(Line::new(index, word)),
        }
    }
    lines
}

/// How far `value` is outside `from` to `to`.
fn gap(value: f64, from: f64, to: f64) -> f64 {
    (from - value).max(value - to).max(0.0)
}

fn order(a: (f64, f64), b: (f64, f64)) -> std::cmp::Ordering {
    a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
}
