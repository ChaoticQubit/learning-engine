use std::cmp::Ordering;

use async_trait::async_trait;
use contract::{BookId, Grade, HighlightId, Memory, QuestionId, Scope, Timestamp};
use gateway_store::{
    Answer, Drawn, NewJob, Part, PlacedQuestion, Question, QuestionState, StoreError, StudyStore,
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

    async fn tie_mark(
        &self,
        scope: &Scope,
        question: QuestionId,
        mark: HighlightId,
    ) -> Result<bool, StoreError> {
        self.step(|state| tie(state, scope, question, mark))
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

    async fn round(
        &self,
        scope: &Scope,
        chosen: &[Part],
        now: Timestamp,
        limit: u32,
    ) -> Result<Drawn, StoreError> {
        self.step(|state| Ok(round(state, scope, chosen, now, limit)))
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
            named_mark(state, scope, new)?;
            state.questions.insert(new.id, (*scope, new.clone()));
            changed = true;
        }
    }
    if changed {
        add_jobs(state, scope, announce)?;
    }
    Ok(())
}

fn tie(
    state: &mut State,
    scope: &Scope,
    question: QuestionId,
    mark: HighlightId,
) -> Result<bool, StoreError> {
    let old = find(&state.questions, scope, &question);
    let Some(old) = old.filter(|old| old.mark.is_none()) else {
        return Ok(false);
    };
    let named = Question {
        mark: Some(mark),
        ..old.clone()
    };
    match named_mark(state, scope, &named) {
        Err(StoreError::NotFound) => return Ok(false),
        other => other?,
    }
    state.questions.insert(question, (*scope, named));
    Ok(true)
}

/// `NotFound` when the question names a mark that is not one of the learner's
/// marks of its book.
fn named_mark(state: &State, scope: &Scope, question: &Question) -> Result<(), StoreError> {
    let Some(mark) = question.mark else {
        return Ok(());
    };
    let held = find(&state.marks, scope, &mark);
    let of_book = held.is_some_and(|held| question.book.is_some_and(|book| held.is_of(book)));
    of_book.then_some(()).ok_or(StoreError::NotFound)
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

fn round(state: &State, scope: &Scope, chosen: &[Part], now: Timestamp, limit: u32) -> Drawn {
    let is_due = |question: &Question| {
        let memory = state.memories.get(&question.id);
        memory.is_none_or(|memory| memory.due() <= now)
    };
    let is_in = |question: &&Question| match chosen {
        [] => is_due(question),
        parts => parts.iter().any(|part| holds(state, scope, part, question)),
    };
    let mut found: Vec<&Question> = owned(&state.questions, scope)
        .filter(|question| question.state == QuestionState::Active)
        .filter(is_in)
        .collect();
    found.sort_by(|a, b| turn(state, a, now).order(&turn(state, b, now)));
    let count = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let total = count(found.len());
    let due = count(found.iter().filter(|question| is_due(question)).count());
    let most = usize::try_from(limit).unwrap_or(usize::MAX);
    let questions = found.into_iter().take(most).cloned().collect();
    Drawn {
        questions,
        total,
        due,
    }
}

fn holds(state: &State, scope: &Scope, part: &Part, question: &Question) -> bool {
    if question.book != Some(part.book) || (part.marked && !of_a_kept_mark(state, scope, question))
    {
        return false;
    }
    let Some(spans) = &part.spans else {
        return true;
    };
    question.place().is_some_and(|place| {
        let takes =
            |span: &gateway_store::Span| span.from <= place && span.to.is_none_or(|to| place < to);
        spans.iter().any(takes)
    })
}

fn of_a_kept_mark(state: &State, scope: &Scope, question: &Question) -> bool {
    let held = question
        .mark
        .and_then(|mark| find(&state.marks, scope, &mark));
    held.is_some_and(|held| held.is_kept())
}

/// Where a question stands in the order of a round.
struct Turn {
    ahead: bool,
    new: bool,
    share: Option<f64>,
    due: Option<Timestamp>,
    id: QuestionId,
}

impl Turn {
    fn order(&self, other: &Self) -> Ordering {
        let larger = |a: Option<f64>, b: Option<f64>| match (a, b) {
            (Some(a), Some(b)) => b.total_cmp(&a),
            _ => b.is_some().cmp(&a.is_some()),
        };
        (self.ahead, self.new)
            .cmp(&(other.ahead, other.new))
            .then_with(|| larger(self.share, other.share))
            .then_with(|| (self.due, self.id).cmp(&(other.due, other.id)))
    }
}

fn turn(state: &State, question: &Question, now: Timestamp) -> Turn {
    let due = state.memories.get(&question.id).map(|memory| memory.due());
    let ahead = due.is_some_and(|due| due > now);
    let answers = state.answers.values().map(|(_, answer)| answer);
    let counted =
        answers.filter(|answer| answer.question == question.id && answer.grade != Grade::Unsure);
    let last = counted.map(|answer| answer.at).max();
    let share = last.zip(due).filter(|(last, due)| ahead && due > last);
    let millis = |from: Timestamp, to: Timestamp| (to.as_millis() - from.as_millis()) as f64;
    Turn {
        ahead,
        new: due.is_none(),
        share: share.map(|(last, due)| millis(last, now) / millis(last, due)),
        due,
        id: question.id,
    }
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
