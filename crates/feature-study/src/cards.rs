use contract::StudyCard;
use gateway_store::Question;
use quiz::Quiz;

/// The cards of one session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cards {
    pub cards: Vec<StudyCard>,
    /// Due questions that have no card because their content cannot be read.
    pub left_out: u32,
}

impl Cards {
    pub(crate) fn of(questions: Vec<Question>) -> Self {
        let mut found = Self {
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
}
