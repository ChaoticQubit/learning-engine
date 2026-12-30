use std::sync::Arc;

use contract::{
    BookId, BookQuestions, HighlightId, NewQuestion, Origin, QuestionCard, QuestionId, Scope,
};
use gateway_store::{Question, QuestionState, StudyStore};
use quiz::Quiz;

use crate::card::card;
use crate::error::{QuestionsError, Refusal};

const MOST_QUOTES: usize = 5;

/// Writing and checking the questions of a learner.
pub struct Questions {
    store: Arc<dyn StudyStore>,
}

impl Questions {
    pub fn new(store: Arc<dyn StudyStore>) -> Self {
        Self { store }
    }

    /// Saves a question as `Active`. Sending it again changes nothing and gives
    /// the card as it is saved now.
    pub async fn add(
        &self,
        scope: &Scope,
        new: NewQuestion,
    ) -> Result<QuestionCard, QuestionsError> {
        self.save(scope, checked(new)?).await
    }

    /// Saves the questions written from one mark as `Active`, all or none.
    pub async fn add_marked(
        &self,
        scope: &Scope,
        mark: HighlightId,
        new: Vec<NewQuestion>,
    ) -> Result<(), QuestionsError> {
        let mut questions = Vec::with_capacity(new.len());
        for one in new {
            questions.push(Question {
                mark: Some(mark),
                ..checked(one)?
            });
        }
        Ok(self.store.add_questions(scope, &questions, &[]).await?)
    }

    pub async fn of_book(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<BookQuestions, QuestionsError> {
        let stored = self.store.questions(scope, book).await?;
        let total = stored.len();
        let cards: Vec<QuestionCard> = stored.into_iter().filter_map(|q| card(q).ok()).collect();
        let unreadable = u32::try_from(total - cards.len()).unwrap_or(u32::MAX);
        Ok(BookQuestions { cards, unreadable })
    }

    pub async fn accept(&self, scope: &Scope, id: QuestionId) -> Result<(), QuestionsError> {
        match self.stored(scope, id).await?.state {
            QuestionState::Active => Ok(()),
            QuestionState::Rejected => Err(QuestionsError::Refused(Refusal::Rejected)),
            QuestionState::Draft | QuestionState::Suspended => {
                self.set(scope, id, QuestionState::Active).await
            }
        }
    }

    pub async fn reject(&self, scope: &Scope, id: QuestionId) -> Result<(), QuestionsError> {
        self.set(scope, id, QuestionState::Rejected).await
    }

    /// Saves `new` in place of `old`, with the origin of `old`, then rejects
    /// `old`. Sending it again finishes a replace that stopped between the two.
    /// A rejected `old` takes only a `new` that is already saved.
    /// Takes a reject back. What the learner remembered of it is kept. A
    /// question that was not rejected stays as it is. [`Questions::accept`]
    /// does not do this, so that a late repeat of it cannot bring one back.
    pub async fn restore(&self, scope: &Scope, id: QuestionId) -> Result<(), QuestionsError> {
        match self.stored(scope, id).await?.state {
            QuestionState::Rejected => self.set(scope, id, QuestionState::Active).await,
            QuestionState::Active | QuestionState::Draft | QuestionState::Suspended => Ok(()),
        }
    }

    pub async fn replace(
        &self,
        scope: &Scope,
        old: QuestionId,
        new: NewQuestion,
    ) -> Result<QuestionCard, QuestionsError> {
        let mut question = checked(new)?;
        if question.id == old {
            return Err(QuestionsError::Refused(Refusal::SameId));
        }
        let before = self.stored(scope, old).await?;
        if before.state == QuestionState::Rejected {
            self.saved_before(scope, question.id).await?;
        }
        question.origin = before.origin;
        let made = self.save(scope, question).await?;
        self.reject(scope, old).await?;
        Ok(made)
    }

    /// Lets a replace be sent again, and nothing else.
    async fn saved_before(&self, scope: &Scope, id: QuestionId) -> Result<(), QuestionsError> {
        match self.store.question(scope, id).await? {
            Some(_) => Ok(()),
            None => Err(QuestionsError::Refused(Refusal::Rejected)),
        }
    }

    async fn save(
        &self,
        scope: &Scope,
        question: Question,
    ) -> Result<QuestionCard, QuestionsError> {
        let id = question.id;
        self.store.add_questions(scope, &[question], &[]).await?;
        Ok(card(self.stored(scope, id).await?)?)
    }

    async fn stored(&self, scope: &Scope, id: QuestionId) -> Result<Question, QuestionsError> {
        let found = self.store.question(scope, id).await?;
        found.ok_or(QuestionsError::NotFound)
    }

    async fn set(
        &self,
        scope: &Scope,
        id: QuestionId,
        state: QuestionState,
    ) -> Result<(), QuestionsError> {
        Ok(self.store.set_state(scope, id, state).await?)
    }
}

/// The question to store, once its quotes and its content pass.
fn checked(new: NewQuestion) -> Result<Question, QuestionsError> {
    if new.quotes.len() > MOST_QUOTES {
        return Err(QuestionsError::Refused(Refusal::TooManyQuotes));
    }
    if new.quotes.iter().any(|quote| quote.text.trim().is_empty()) {
        return Err(QuestionsError::Refused(Refusal::BlankQuote));
    }
    let quiz = Quiz::try_from(new.content)?;
    Ok(Question {
        id: new.id,
        book: Some(new.book),
        format: quiz.format().to_owned(),
        content: quiz.content(),
        origin: Origin::Book,
        quotes: new.quotes,
        state: QuestionState::Active,
        mark: None,
    })
}
