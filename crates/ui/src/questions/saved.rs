use contract::{ChoiceContent, ClozeContent, Content, TypedContent};

use crate::questions::draft::{Draft, Kind};
use crate::questions::gap::{Phrase, word_at};

impl Draft {
    /// What a change of a proposal starts from. A word can then be blanked
    /// in its `passage`, also when it was not proposed with a gap.
    pub fn from_proposal(content: &Content, passage: &str) -> Self {
        let mut draft = Self::from_content(content);
        if draft.text.is_empty() {
            passage.clone_into(&mut draft.text);
        }
        draft
    }

    /// What an edit of a saved question starts from.
    pub fn from_content(content: &Content) -> Self {
        match content {
            Content::Typed(typed) => from_typed(typed),
            Content::Cloze(cloze) => from_cloze(cloze),
            Content::Choice(choice) => from_choice(choice),
        }
    }
}

fn from_typed(typed: &TypedContent) -> Draft {
    Draft {
        prompt: typed.prompt.clone(),
        answer: typed.accepted.first().cloned().unwrap_or_default(),
        others: rest(&typed.accepted),
        wrong: typed.wrong.clone(),
        ..Draft::default()
    }
}

fn from_cloze(cloze: &ClozeContent) -> Draft {
    let word = cloze.accepted.first().map_or("", String::as_str);
    let text = format!("{}{word}{}", cloze.before, cloze.after);
    let start = cloze.before.len();
    let blank = word_at(&text, start);
    let end = start + word.len();
    Draft {
        kind: Kind::Cloze,
        blank,
        phrase: blank.map(|word| Phrase { word, start, end }),
        others: rest(&cloze.accepted),
        wrong: cloze.wrong.clone(),
        text,
        ..Draft::default()
    }
}

fn from_choice(choice: &ChoiceContent) -> Draft {
    let wrong = choice.options.iter().enumerate();
    let wrong = wrong.filter(|(index, _)| *index != choice.right);
    let wrong: Vec<&str> = wrong.map(|(_, option)| option.as_str()).collect();
    Draft {
        kind: Kind::Choice,
        prompt: choice.prompt.clone(),
        answer: choice
            .options
            .get(choice.right)
            .cloned()
            .unwrap_or_default(),
        others: wrong.join("\n"),
        right_at: Some(choice.right),
        ..Draft::default()
    }
}

fn rest(accepted: &[String]) -> String {
    accepted.get(1..).unwrap_or_default().join("\n")
}
