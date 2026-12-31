use contract::{Content, QuestionCard};
use gateway_store::Question;
use quiz::{Quiz, QuizError};

pub(crate) fn card(question: Question) -> Result<QuestionCard, QuizError> {
    let quiz = Quiz::read(&question.format, &question.content)?;
    Ok(QuestionCard {
        id: question.id,
        book: question.book,
        content: Content::from(&quiz),
        quotes: question.quotes,
        origin: question.origin,
        state: question.state,
        mark: question.mark,
    })
}
