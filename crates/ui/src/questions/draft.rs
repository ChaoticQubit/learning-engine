use contract::{ChoiceContent, ClozeContent, Content, TypedContent};

use crate::questions::gap::{Phrase, cut};

/// The most wrong answers a choice may have.
const MOST_WRONG: usize = 7;

/// How a question is asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Typed,
    Cloze,
    Choice,
}

/// A question while it is written. Each kind reads the fields it needs, so
/// that changing the kind loses nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub kind: Kind,
    pub prompt: String,
    pub answer: String,
    /// One on each line: further accepted answers, or the wrong options.
    pub others: String,
    /// The text a word is blanked in, and which word.
    pub text: String,
    pub blank: Option<usize>,
    /// The gap of a saved question, which may be longer than one word. It
    /// holds until a word is picked.
    pub(crate) phrase: Option<Phrase>,
    /// Known wrong answers of a saved question, which no field shows.
    pub(crate) wrong: Vec<String>,
    /// Where the right option of a saved choice stands.
    pub(crate) right_at: Option<usize>,
}

impl Draft {
    pub fn new(passage: &str) -> Self {
        Self {
            text: passage.to_owned(),
            ..Self::default()
        }
    }

    /// The question to save, or what to tell the learner is missing. `seed`
    /// puts the right option of a new choice.
    pub fn content(&self, seed: usize) -> Result<Content, &'static str> {
        match self.kind {
            Kind::Typed => self.typed(),
            Kind::Cloze => self.cloze(),
            Kind::Choice => self.choice(seed),
        }
    }

    fn typed(&self) -> Result<Content, &'static str> {
        let prompt = given(&self.prompt, "Write the question.")?;
        let answer = given(&self.answer, "Write the answer.")?;
        let mut accepted = vec![answer];
        accepted.extend(lines(&self.others));
        let wrong = self.wrong.clone();
        Ok(Content::Typed(TypedContent {
            prompt,
            accepted,
            wrong,
        }))
    }

    fn cloze(&self) -> Result<Content, &'static str> {
        let chosen = self.blank.and_then(|index| self.gap(index));
        let (before, word, after) = chosen.ok_or("Pick the word to blank.")?;
        if before.trim().is_empty() && after.trim().is_empty() {
            return Err("Keep some words around the gap.");
        }
        let mut accepted = vec![word.to_owned()];
        accepted.extend(lines(&self.others));
        Ok(Content::Cloze(ClozeContent {
            before: before.to_owned(),
            after: after.to_owned(),
            accepted,
            wrong: self.wrong.clone(),
        }))
    }

    /// Blanks the word at `index`, alone.
    pub fn pick(&mut self, index: usize) {
        self.blank = Some(index);
        self.phrase = None;
    }

    /// Whether the word at `index` stands in the gap.
    pub fn blanks(&self, index: usize) -> bool {
        match self.phrase {
            Some(phrase) => phrase.holds(&self.text, index),
            None => self.blank == Some(index),
        }
    }

    fn gap(&self, index: usize) -> Option<(&str, &str, &str)> {
        match self.phrase {
            Some(phrase) => phrase.cut(&self.text),
            None => cut(&self.text, index),
        }
    }

    fn choice(&self, seed: usize) -> Result<Content, &'static str> {
        let prompt = given(&self.prompt, "Write the question.")?;
        let answer = given(&self.answer, "Write the right answer.")?;
        let mut options = lines(&self.others);
        if options.is_empty() || options.len() > MOST_WRONG {
            return Err("Write 1 to 7 wrong answers, one on each line.");
        }
        let places = options.len() + 1;
        let right = self.right_at.map_or(seed % places, |at| at.min(places - 1));
        options.insert(right, answer);
        if (1..places).any(|at| options[..at].contains(&options[at])) {
            return Err("Two options are the same.");
        }
        Ok(Content::Choice(ChoiceContent {
            prompt,
            options,
            right,
        }))
    }
}

fn given(text: &str, missing: &'static str) -> Result<String, &'static str> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned()).ok_or(missing)
}

fn lines(text: &str) -> Vec<String> {
    let lines = text.lines().map(str::trim);
    let lines = lines.filter(|line| !line.is_empty());
    lines.map(str::to_owned).collect()
}
