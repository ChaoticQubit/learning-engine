use std::collections::HashMap;

use contract::PageIndex;

use crate::found::{Figure, Mention};
use crate::limits::{
    MOST_AROUND_LETTERS, MOST_HELD_LETTERS, MOST_MENTIONS, MOST_NAMED, MOST_SENTENCE_LETTERS,
};
use crate::sentences::{Named, named};
use crate::text::cut;
use crate::words::Kind;

/// The letters that go with a sentence, before its start and from it on.
const BEFORE: usize = 600;
const AFTER: usize = 1_600;
const PASSAGES: usize = 3;
const BETWEEN: &str = "\n---\n";

/// What a book says of one number.
#[derive(Default)]
struct Said {
    mentions: Vec<Mention>,
    around: String,
    passages: usize,
}

/// The sentences seen so far, by the figure or table they name.
#[derive(Default)]
pub(crate) struct Gathered {
    said: HashMap<(Kind, String), Said>,
    held: usize,
}

impl Gathered {
    /// Adds what the text of a page names. Pages may come in any order.
    pub(crate) fn page(&mut self, page: PageIndex, text: &str) {
        for one in named(text) {
            if self.held >= MOST_HELD_LETTERS {
                return;
            }
            self.add(page, text, one);
        }
    }

    fn add(&mut self, page: PageIndex, text: &str, one: Named) {
        let full = self.said.len() >= MOST_NAMED;
        let key = (one.kind, one.label);
        if full && !self.said.contains_key(&key) {
            return;
        }
        let said = self.said.entry(key).or_default();
        let listed = text[one.sentence.clone()].contains("....");
        if listed || said.mentions.len() >= MOST_MENTIONS {
            return;
        }
        let mut sentence = text[one.sentence.clone()].to_owned();
        cut(&mut sentence, MOST_SENTENCE_LETTERS);
        let mention = Mention { page, sentence };
        if said.mentions.contains(&mention) {
            return;
        }
        self.held += mention.sentence.len();
        said.mentions.push(mention);
        if said.passages < PASSAGES {
            self.held += said.surround(text, one.sentence.start);
        }
    }

    /// Gives each figure what the book says of it, in the order of pages.
    pub(crate) fn tell(mut self, figures: &mut [Figure]) {
        for said in self.said.values_mut() {
            said.mentions.sort_by_key(|mention| mention.page);
        }
        let mut given = 0;
        for figure in figures {
            let key = (figure.kind, figure.label.clone());
            let Some(said) = self.said.get(&key).filter(|_| given < MOST_HELD_LETTERS) else {
                continue;
            };
            let sentences = said.mentions.iter().map(|one| one.sentence.len());
            given += said.around.len() + sentences.sum::<usize>();
            figure.mentions.clone_from(&said.mentions);
            figure.around.clone_from(&said.around);
        }
    }
}

impl Said {
    /// Keeps the text around the letter at `at`, and says how long it is.
    fn surround(&mut self, text: &str, at: usize) -> usize {
        let before = text[..at].char_indices().rev().nth(BEFORE - 1);
        let from = before.map_or(0, |(from, _)| from);
        let after = text[at..].char_indices().nth(AFTER);
        let end = after.map_or(text.len(), |(length, _)| at + length);
        let passage = &text[from..end];
        if !self.around.is_empty() {
            self.around.push_str(BETWEEN);
        }
        self.around.push_str(passage);
        self.passages += 1;
        cut(&mut self.around, MOST_AROUND_LETTERS);
        passage.len()
    }
}
