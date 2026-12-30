use contract::{ChoiceContent, Content, QuestionKind};
use serde::Deserialize;

/// A short answer has at most this many words. A longer one is in own words.
pub(crate) const SHORT_WORDS: usize = 4;

/// A form with more than this many of ten questions of a book is closed.
const MOST_IN_TEN: usize = 3;
/// A form with fewer questions than this is never closed.
const LEAST_TO_CLOSE: usize = 2;

/// What a question is to the learner. Each is stored as one of the formats
/// that exist: a `Truth` as a choice, `Short` and `Words` as typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Form {
    #[serde(rename = "single_choice")]
    Choice,
    #[serde(rename = "true_false")]
    Truth,
    #[serde(rename = "blank")]
    Gap,
    #[serde(rename = "short")]
    Short,
    #[serde(rename = "own_words")]
    Words,
}

impl Form {
    const ALL: [Self; 5] = [
        Self::Choice,
        Self::Truth,
        Self::Gap,
        Self::Short,
        Self::Words,
    ];

    pub fn of(content: &Content) -> Self {
        match content {
            Content::Choice(choice) if is_truth(choice) => Self::Truth,
            Content::Choice(_) => Self::Choice,
            Content::Cloze(_) => Self::Gap,
            Content::Typed(typed) => Self::of_answer(&typed.accepted[0]),
        }
    }

    /// The form of a typed question with `answer`.
    pub(crate) fn of_answer(answer: &str) -> Self {
        let short = answer.split_whitespace().count() <= SHORT_WORDS;
        if short { Self::Short } else { Self::Words }
    }

    fn kind(self) -> QuestionKind {
        match self {
            Self::Choice | Self::Truth => QuestionKind::Choice,
            Self::Gap => QuestionKind::Blank,
            Self::Short | Self::Words => QuestionKind::Typed,
        }
    }
}

fn is_truth(choice: &ChoiceContent) -> bool {
    let mut options: Vec<&str> = choice.options.iter().map(String::as_str).collect();
    options.sort_unstable();
    options == ["False", "True"]
}

/// The forms a model may write, given the wished kinds and the forms of the
/// book's questions. Fewer kinds than there are were chosen by hand, and then
/// their forms are open whatever the book holds.
pub fn open_forms(kinds: &[QuestionKind], made: &[Form]) -> Vec<Form> {
    let wished = Form::ALL.into_iter();
    let wished: Vec<Form> = wished.filter(|form| kinds.contains(&form.kind())).collect();
    if wished.len() < Form::ALL.len() {
        return wished;
    }
    let is_open = |form: &Form| {
        let count = made.iter().filter(|&one| one == form).count();
        count < LEAST_TO_CLOSE || count * 10 <= made.len() * MOST_IN_TEN
    };
    let open: Vec<Form> = wished.iter().copied().filter(is_open).collect();
    if open.is_empty() { wished } else { open }
}
