use async_trait::async_trait;
use contract::{BookId, Memory, QuestionId, Scope, Timestamp};
use gateway_store::{
    Answer, NewJob, PlacedQuestion, Question, QuestionState, StoreError, StudyStore,
};

use super::MemoryStore;
use super::jobs::add_jobs;
use super::store::{State, find, known, owned};

#[async_trait]
impl StudyStore for MemoryStore {
    async fn add_questions(
        &self,
        scope: &Scope,
        questions: &[Question],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(|state| add_questions(state, scope, questions, announce))
    }

    async fn question(
        &self,
        scope: &Scope,
        id: QuestionId,
    ) -> Result<Option<Question>, StoreError> {
        self.step(|state| Ok(find(&state.questions, scope, &id).cloned()))
    }

    async fn questions(&self, scope: &Scope, book: BookId) -> Result<Vec<Question>, StoreError> {
        self.step(|state| {
            let mut questions: Vec<Question> = owned(&state.questions, scope)
                .filter(|question| question.book == Some(book))
                .cloned()
                .collect();
            questions.sort_by_key(|question| question.id);
            Ok(questions)
        })
    }

    async fn question_places(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError> {
        self.step(|state| Ok(places(state, scope, book)))
    }

    async fn set_state(
        &self,
        scope: &Scope,
        id: QuestionId,
        new: QuestionState,
    ) -> Result<(), StoreError> {
        self.step(|state| {
            asked(state, scope, id)?;
            if let Some((_, question)) = state.questions.get_mut(&id) {
                question.state = new;
            }
            Ok(())
        })
    }

    async fn due(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<Vec<Question>, StoreError> {
        self.step(|state| Ok(due(state, scope, now, limit)))
    }

    async fn memory(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Option<Memory>, StoreError> {
        self.step(|state| {
            asked(state, scope, question)?;
            Ok(state.memories.get(&question).copied())
        })
    }

    async fn record_answer(
        &self,
        scope: &Scope,
        answer: &Answer,
        memory: Option<Memory>,
    ) -> Result<(), StoreError> {
        self.step(|state| record_answer(state, scope, answer, memory))
    }

    async fn answers(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Vec<Answer>, StoreError> {
        self.step(|state| {
            asked(state, scope, question)?;
            let mut answers: Vec<Answer> = owned(&state.answers, scope)
                .filter(|answer| answer.question == question)
                .cloned()
                .collect();
            answers.sort_by_key(|answer| (answer.at, answer.id));
            Ok(answers)
        })
    }
}

/// `NotFound` unless the learner has the question.
fn asked(state: &State, scope: &Scope, id: QuestionId) -> Result<(), StoreError> {
    find(&state.questions, scope, &id)
        .map(drop)
        .ok_or(StoreError::NotFound)
}

fn add_questions(
    state: &mut State,
    scope: &Scope,
    questions: &[Question],
    announce: &[NewJob],
) -> Result<(), StoreError> {
    let mut changed = false;
    for new in questions {
        let same = |old: &Question| {
            let restated = Question {
                state: new.state,
                ..old.clone()
            };
            restated == *new
        };
        if !known(&state.questions, scope, &new.id, same)? {
            state.questions.insert(new.id, (*scope, new.clone()));
            changed = true;
        }
    }
    if changed {
        add_jobs(state, scope, announce)?;
    }
    Ok(())
}

fn due(state: &State, scope: &Scope, now: Timestamp, limit: u32) -> Vec<Question> {
    let mut waiting: Vec<(Option<Timestamp>, &Question)> = owned(&state.questions, scope)
        .filter(|question| question.state == QuestionState::Active)
        .map(|question| {
            let due = state.memories.get(&question.id).map(|memory| memory.due());
            (due, question)
        })
        .filter(|(due, _)| due.is_none_or(|due| due <= now))
        .collect();
    waiting.sort_by_key(|(due, question)| (due.is_none(), *due, question.id));
    waiting
        .into_iter()
        .take(usize::try_from(limit).unwrap_or(usize::MAX))
        .map(|(_, question)| question.clone())
        .collect()
}

fn record_answer(
    state: &mut State,
    scope: &Scope,
    answer: &Answer,
    memory: Option<Memory>,
) -> Result<(), StoreError> {
    asked(state, scope, answer.question)?;
    if known(&state.answers, scope, &answer.id, |old| old == answer)? {
        return Ok(());
    }
    state.answers.insert(answer.id, (*scope, answer.clone()));
    if let Some(memory) = memory {
        state.memories.insert(answer.question, memory);
    }
    Ok(())
}

fn places(state: &State, scope: &Scope, book: BookId) -> Vec<PlacedQuestion> {
    let mut questions: Vec<&Question> = owned(&state.questions, scope)
        .filter(|question| question.book == Some(book))
        .collect();
    questions.sort_by_key(|question| (question.place(), question.id));
    let placed = |question: &Question| PlacedQuestion {
        place: question.place(),
        state: question.state,
        due: state.memories.get(&question.id).map(|memory| memory.due()),
    };
    questions.into_iter().map(placed).collect()
}
