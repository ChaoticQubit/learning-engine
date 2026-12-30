//! The runs of words that a label could be: along a row, and on into the row
//! below.

use std::collections::BTreeSet;

use crate::area::Area;
use crate::letters::Sought;
use crate::seen::Seen;
use crate::{MOST_RUNS, TooMuch};

/// The widest space between two words of one label in a row, and the highest
/// between two of its rows, as shares of the height of its letters.
pub(crate) const WORD_GAP: f32 = 1.0;
const ROW_GAP: f32 = 0.8;

/// The most words of a run, signs that stand alone among them.
const MOST_WORDS_IN_A_RUN: usize = 40;

pub(crate) struct Chain {
    /// The places of its words in the list, in order of the places.
    pub(crate) words: Vec<usize>,
    pub(crate) letters: String,
    /// One box for each row.
    pub(crate) rows: Vec<Area>,
    pub(crate) tall: f32,
}

impl Chain {
    pub(crate) fn holds(&self, word: usize) -> bool {
        self.words.binary_search(&word).is_ok()
    }

    pub(crate) fn around(&self) -> Area {
        let rows = self.rows.iter().copied();
        rows.reduce(Area::with).expect("a run has a row")
    }
}

#[derive(Default)]
struct Next {
    beside: Vec<usize>,
    below: Vec<usize>,
}

fn next(words: &[Seen], from: &Seen) -> Next {
    let mut next = Next::default();
    let (across, down) = from.area.middle();
    for (at, word) in words.iter().enumerate() {
        let tall = from.tall.max(word.tall);
        let level = (word.area.middle().1 - down).abs() < from.tall.min(word.tall) / 2.0;
        let gap = word.area.left - from.area.right;
        if level && word.area.middle().0 > across && gap < tall * WORD_GAP {
            next.beside.push(at);
        } else if word.area.top > down && word.area.top - from.area.bottom < tall * ROW_GAP {
            next.below.push(at);
        }
    }
    next
}

struct Walk<'a> {
    words: &'a [Seen],
    next: Vec<Next>,
    sought: &'a Sought,
    steps: usize,
    found: Vec<Chain>,
    held: BTreeSet<Vec<usize>>,
}

/// Every run that reads like the start of a sought label, or all of it, and
/// starts and ends with a word that has letters.
pub(crate) fn chains(words: &[Seen], sought: &Sought) -> Result<Vec<Chain>, TooMuch> {
    let mut walk = Walk {
        words,
        next: words.iter().map(|word| next(words, word)).collect(),
        sought,
        steps: 0,
        found: Vec::new(),
        held: BTreeSet::new(),
    };
    for (at, word) in words.iter().enumerate() {
        if !word.letters.is_empty() {
            let chain = Chain {
                words: Vec::new(),
                letters: String::new(),
                rows: Vec::new(),
                tall: 0.0,
            };
            walk.take(&chain, at, false)?;
        }
    }
    Ok(walk.found)
}

impl Walk<'_> {
    /// Follows the run that `chain` and then the word `at` make.
    fn take(&mut self, chain: &Chain, at: usize, new_row: bool) -> Result<(), TooMuch> {
        let word = &self.words[at];
        let letters = [chain.letters.as_str(), word.letters.as_str()].concat();
        let full = chain.words.len() >= MOST_WORDS_IN_A_RUN;
        if full || chain.holds(at) || !self.sought.may_become(&letters) {
            return Ok(());
        }
        self.steps += 1;
        if self.steps > MOST_RUNS {
            return Err(TooMuch);
        }
        let grown = grown(chain, at, word, new_row, letters);
        if !word.letters.is_empty() && self.held.insert(grown.words.clone()) {
            self.found.push(Chain {
                words: grown.words.clone(),
                letters: grown.letters.clone(),
                rows: grown.rows.clone(),
                tall: grown.tall,
            });
        }
        self.follow(&grown, at)
    }

    fn follow(&mut self, chain: &Chain, last: usize) -> Result<(), TooMuch> {
        for place in 0..self.next[last].beside.len() {
            self.take(chain, self.next[last].beside[place], false)?;
        }
        let row = chain.rows.last().copied().expect("a run has a row");
        for place in 0..self.next[last].below.len() {
            let at = self.next[last].below[place];
            let under = self.words[at].area;
            let reach = chain.tall * WORD_GAP * 2.0;
            if under.left < row.right + reach && row.left - reach < under.right {
                self.take(chain, at, true)?;
            }
        }
        Ok(())
    }
}

fn grown(chain: &Chain, at: usize, word: &Seen, new_row: bool, letters: String) -> Chain {
    let mut words = chain.words.clone();
    words.insert(words.partition_point(|&held| held < at), at);
    let mut rows = chain.rows.clone();
    match rows.last_mut() {
        Some(row) if !new_row => *row = row.with(word.area),
        _ => rows.push(word.area),
    }
    Chain {
        words,
        letters,
        rows,
        tall: chain.tall.max(word.tall),
    }
}
