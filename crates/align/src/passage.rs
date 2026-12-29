use contract::{CharRange, PageIndex};

use crate::letters::Letters;
use crate::spread::Spread;

/// The share of the letters of some read words that must stand on the page for
/// their range to be given.
const LEAST_SHARE: f64 = 0.5;

/// The characters of the book's own text that a run of read words stands for,
/// in one part for each page they are on, with the share of their letters that stand there.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub parts: Vec<(PageIndex, CharRange)>,
    pub confidence: f64,
}

/// Start and end among the characters of the first and of the second page.
type Spans = [Option<(u32, u32)>; 2];

/// What became of one read word: how many of its letters it has on the pages,
/// and from where to where the words that hold them reach.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Heard {
    letters: u32,
    same: u32,
    at: Spans,
}

impl Heard {
    /// One for each of the `count` words of the reading.
    pub(crate) fn all(count: usize, read: &Letters, on: &Spread, places: &Places) -> Vec<Self> {
        let mut heard = vec![Self::default(); count];
        let letters = read.signs.iter().zip(&read.word);
        for ((&sign, &word), &place) in letters.zip(places) {
            heard[word as usize].hear(sign, place, on);
        }
        heard
    }

    fn hear(&mut self, sign: char, place: Option<usize>, on: &Spread) {
        self.letters += 1;
        let Some(at) = place else {
            return;
        };
        self.same += u32::from(on.letters.signs[at] == sign);
        let (page, span) = on.place(at);
        self.at[page] = Some(reach(self.at[page], span));
    }
}

fn reach(so_far: Option<(u32, u32)>, more: (u32, u32)) -> (u32, u32) {
    let (start, end) = so_far.unwrap_or(more);
    (start.min(more.0), end.max(more.1))
}

/// For each letter of the reading, the letter of the pages it stands for.
type Places = [Option<usize>];

/// `first` is the page that the first of the two spans of a word is on.
pub(crate) fn passage(heard: &[Heard], first: u32) -> Option<Passage> {
    let letters: u32 = heard.iter().map(|word| word.letters).sum();
    let same: u32 = heard.iter().map(|word| word.same).sum();
    let confidence = f64::from(same) / f64::from(letters.max(1));
    let part = |slot: usize| {
        let spans = heard.iter().filter_map(|word| word.at[slot]);
        let (start, end) = spans.reduce(|a, b| reach(Some(a), b))?;
        let range = CharRange::new(start, end).ok()?;
        Some((PageIndex::new(first + slot as u32), range))
    };
    let parts: Vec<_> = (0..2).filter_map(part).collect();
    (confidence >= LEAST_SHARE && !parts.is_empty()).then_some(Passage { parts, confidence })
}
