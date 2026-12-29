use contract::{StudyCard, StudyCards};
use gateway_store::Question;
use quiz::Quiz;

/// A card for each question that can be read.
pub(crate) fn cards_of(questions: Vec<Question>) -> StudyCards {
    let mut found = StudyCards {
        cards: Vec::new(),
        left_out: 0,
    };
    for question in questions {
        match Quiz::read(&question.format, &question.content) {
            Ok(quiz) => found.cards.push(StudyCard {
                question: question.id,
                book: question.book,
                ask: quiz.ask(),
            }),
            Err(_) => found.left_out += 1,
        }
    }
    found
}
