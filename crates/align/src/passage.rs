use contract::{CharRange, PageIndex};

use crate::letters::Letters;

/// The share of the letters of some read words that must stand on the page for
/// their range to be given.
const LEAST_SHARE: f64 = 0.5;

/// The characters of the book's own text that a run of read words stands for,
/// with the share of their letters that stand there.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub parts: Vec<(PageIndex, CharRange)>,
    pub confidence: f64,
}

/// What became of one read word on the page: how many of its letters it has
/// there, and from where to where the words that hold them reach.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Heard {
    letters: u32,
    same: u32,
    at: Option<(u32, u32)>,
}

impl Heard {
    /// One for each of the `count` words of the reading.
    pub(crate) fn all(count: usize, read: &Letters, page: &Page, places: &Places) -> Vec<Self> {
        let mut heard = vec![Self::default(); count];
        let letters = read.signs.iter().zip(&read.word);
        for ((&sign, &word), &place) in letters.zip(places) {
            heard[word as usize].hear(sign, place, page);
        }
        heard
    }

    fn hear(&mut self, sign: char, place: Option<usize>, page: &Page) {
        self.letters += 1;
        let Some(at) = place else {
            return;
        };
        self.same += u32::from(page.letters.signs[at] == sign);
        let (start, end) = page.spans[page.letters.word[at] as usize];
        let (first, last) = self.at.unwrap_or((start, end));
        self.at = Some((first.min(start), last.max(end)));
    }
}

/// The letters of a page and the characters each of its words stands at.
pub(crate) struct Page {
    pub(crate) letters: Letters,
    spans: Vec<(u32, u32)>,
}

impl Page {
    pub(crate) fn new(text: &str) -> Self {
        let (letters, spans) = Letters::of_page(text);
        Self { letters, spans }
    }
}

/// For each letter of the reading, the letter of the page it stands for.
type Places = [Option<usize>];

pub(crate) fn passage(heard: &[Heard], page: PageIndex) -> Option<Passage> {
    let letters: u32 = heard.iter().map(|word| word.letters).sum();
    let same: u32 = heard.iter().map(|word| word.same).sum();
    let confidence = f64::from(same) / f64::from(letters.max(1));
    let places = heard.iter().filter_map(|word| word.at);
    let (start, end) = places.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
    let range = CharRange::new(start, end).ok()?;
    (confidence >= LEAST_SHARE).then(|| Passage {
        parts: vec![(page, range)],
        confidence,
    })
}
