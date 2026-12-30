use std::collections::HashSet;

use contract::Content;

use crate::form::Form;
use crate::shown::{solution, stem};
use crate::words::plain;

/// Two questions that share this many in ten of the words of the shorter one
/// ask the same.
const SHARED_IN_TEN: usize = 6;
/// A question with fewer words that say something is compared by its answer
/// alone.
const FEWEST_WORDS: usize = 3;
/// Words that say nothing of the matter.
const STOP: &str = " a an and are as at be by do does for from how in is it its of on or that the to true false what when which who why with ";

struct Entry {
    answer: Option<String>,
    words: HashSet<String>,
}

impl Entry {
    /// An answer in own words and a true or false are never the same answer
    /// twice.
    fn new(content: &Content) -> Self {
        let form = Form::of(content);
        let named = !matches!(form, Form::Truth | Form::Words);
        let answer = named.then(|| plain(solution(content)));
        let said = format!(
            "{} {}",
            stem(content),
            answer.as_deref().unwrap_or_default()
        );
        let words = plain(&said);
        let words = words.split_whitespace();
        let words = words.filter(|word| !STOP.contains(&format!(" {word} ")));
        Self {
            words: words.map(str::to_owned).collect(),
            answer,
        }
    }

    fn repeats(&self, other: &Self) -> bool {
        if self.answer.is_some() && self.answer == other.answer {
            return true;
        }
        let fewer = self.words.len().min(other.words.len());
        let shared = self.words.intersection(&other.words).count();
        fewer >= FEWEST_WORDS && shared * 10 >= fewer * SHARED_IN_TEN
    }
}

/// What the questions of a book ask already.
pub(crate) struct Known(Vec<Entry>);

impl Known {
    pub(crate) fn of(questions: &[Content]) -> Self {
        Self(questions.iter().map(Entry::new).collect())
    }

    /// The positions of all that `content` repeats, in the order they came.
    pub(crate) fn repeated(&self, content: &Content) -> Vec<usize> {
        let new = Entry::new(content);
        let entries = self.0.iter().enumerate();
        let same = entries.filter(|(_, known)| known.repeats(&new));
        same.map(|(at, _)| at).collect()
    }

    pub(crate) fn add(&mut self, content: &Content) {
        self.0.push(Entry::new(content));
    }
}
