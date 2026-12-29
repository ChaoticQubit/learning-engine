use contract::{Content, QuestionCard};
use gateway_store::Question;
use quiz::{Quiz, QuizError};

/// The questions of a book, and how many more could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub cards: Vec<QuestionCard>,
    pub unreadable: u32,
}

pub(crate) fn card(question: Question) -> Result<QuestionCard, QuizError> {
    let quiz = Quiz::read(&question.format, &question.content)?;
    Ok(QuestionCard {
        id: question.id,
        book: question.book,
        content: Content::from(&quiz),
        quotes: question.quotes,
        origin: question.origin,
        state: question.state,
    })
}
