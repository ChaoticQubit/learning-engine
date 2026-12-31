use std::sync::Arc;

use contract::{
    CharRange, ChoiceContent, Chosen, Content, HighlightId, MarkState, NewQuestion, PageIndex,
    QuestionId, Quote, RoundRequest, StudyScope,
};
use gateway_store::{JobStore, MarkStore, Question, QuestionState, StudyStore};
use serde_json::json;
use testkit::ScriptedModel;
use testkit::samples::{id, scope};

use crate::mark_app::App;
use crate::mark_replies::{Reply, agreeing, good, nothing, unanswered};

const FIRST_SENTENCE: (u32, u32) = (0, 34);

/// The calls of one try whose only question is the one about the first
/// sentence.
fn that_one() -> [Reply; 3] {
    let [first, ..] = good();
    [first, nothing(), nothing()]
}

/// Both tries of the first mark end as `first` and `second` say, and the other
/// two marks get their questions.
fn tries(first: [Reply; 3], second: [Reply; 3]) -> Vec<Reply> {
    let [_, fades, sleep] = good();
    let all = first.into_iter().chain([fades, sleep]);
    all.chain(second).collect()
}

fn always_that_one() -> Vec<Reply> {
    tries(that_one(), that_one())
}

/// A choice, so that the held questions close no form that the model writes.
fn choice() -> Content {
    Content::Choice(ChoiceContent {
        prompt: "Which of these is the fly-wheel of society?".into(),
        options: vec!["Habit".into(), "Money".into(), "Custom".into()],
        right: 0,
    })
}

/// Saves a question of the learner that the first of [`good`] repeats, with a
/// quote at these characters of this page.
async fn holds(app: &App, number: u128, page: u32, range: (u32, u32)) -> QuestionId {
    let new = NewQuestion {
        id: id(number),
        book: app.made.book,
        content: choice(),
        quotes: vec![Quote {
            text: "Habit".into(),
            page: PageIndex::new(page),
            range: CharRange::new(range.0, range.1).expect("a range"),
            boxes: Vec::new(),
        }],
    };
    let saved = app.engine.questions().add(&scope(1), new).await;
    saved.expect("saved").id
}

async fn stored(app: &App, question: QuestionId) -> Question {
    let found = app.made.store.question(&scope(1), question).await;
    found.expect("read").expect("a question")
}

async fn named_by(app: &App, question: QuestionId) -> Option<HighlightId> {
    stored(app, question).await.mark
}

/// The first wish ends with these counts, and the held question names `mark`.
async fn ends(app: &App, held: QuestionId, mark: Option<usize>, counts: [u32; 4]) {
    app.start().await;
    app.finishes(counts).await;
    let mark = mark.map(|at| app.made.marks[at]);
    assert_eq!(named_by(app, held).await, mark);
}

#[tokio::test]
async fn a_mark_that_is_asked_about_already_is_tied_to_that_question() {
    let app = App::new(&agreeing(always_that_one())).await;
    let held = holds(&app, 900, 0, (0, 33)).await;
    let before = stored(&app, held).await;

    ends(&app, held, Some(0), [3, 3, 3, 0]).await;
    let named = Question {
        mark: Some(app.made.marks[0]),
        ..before
    };
    assert_eq!(stored(&app, held).await, named);
    let marked = Chosen {
        book: app.made.book,
        section: None,
        marked: true,
    };
    let asked = RoundRequest {
        scope: StudyScope(vec![marked]),
        limit: None,
    };
    let round = app.engine.study().round(&scope(1), &asked).await;
    let cards = round.expect("a round").cards;
    assert!(cards.iter().any(|card| card.question == held));
}

#[tokio::test]
async fn the_same_answer_elsewhere_leaves_the_mark_without_a_question() {
    for (page, range) in [(1, FIRST_SENTENCE), (0, (35, 71))] {
        let app = App::new(&agreeing(always_that_one())).await;
        let held = holds(&app, 900, page, range).await;
        ends(&app, held, None, [3, 3, 2, 1]).await;
    }
}

#[tokio::test]
async fn of_two_it_repeats_the_one_at_the_mark_is_tied() {
    let app = App::new(&agreeing(always_that_one())).await;
    let elsewhere = holds(&app, 900, 1, FIRST_SENTENCE).await;
    let here = holds(&app, 901, 0, FIRST_SENTENCE).await;
    ends(&app, here, Some(0), [3, 3, 3, 0]).await;
    assert_eq!(named_by(&app, elsewhere).await, None);
}

#[tokio::test]
async fn a_question_set_aside_is_not_tied() {
    let app = App::new(&agreeing(always_that_one())).await;
    let held = holds(&app, 900, 0, FIRST_SENTENCE).await;
    let store = &app.made.store;
    let learner = scope(1);
    let set = store.set_state(&learner, held, QuestionState::Suspended);
    set.await.expect("set aside");
    ends(&app, held, None, [3, 3, 2, 1]).await;
}

#[tokio::test]
async fn a_question_that_names_a_removed_mark_stays_with_it() {
    let app = App::new(&agreeing(
        that_one()
            .into_iter()
            .chain([good()[1].clone()])
            .chain(that_one()),
    ))
    .await;
    let held = holds(&app, 900, 0, FIRST_SENTENCE).await;
    let (store, learner) = (&app.made.store, scope(1));
    let removed = app.made.marks[2];
    let tied = store.tie_mark(&learner, held, removed).await;
    assert!(tied.expect("tied"));
    let state = store.set_mark_state(&learner, removed, MarkState::Removed);
    state.await.expect("removed");
    ends(&app, held, Some(2), [2, 2, 1, 1]).await;
}

#[tokio::test]
async fn of_two_marks_that_repeat_one_question_one_gets_it() {
    let replies = [that_one(), that_one(), that_one(), that_one()];
    let model = agreeing(replies.into_iter().flatten());
    let app = App::with_marks_at(&model, &[&[(0, 5)], &[(13, 22)]]).await;
    let held = holds(&app, 900, 0, FIRST_SENTENCE).await;
    ends(&app, held, Some(0), [2, 2, 1, 1]).await;
}

#[tokio::test]
async fn the_last_try_of_a_mark_decides() {
    let replies = tries(that_one(), unanswered());
    let app = App::new(&agreeing(replies)).await;
    let held = holds(&app, 900, 0, FIRST_SENTENCE).await;
    ends(&app, held, None, [3, 3, 2, 1]).await;
}

#[tokio::test]
async fn a_try_that_got_further_than_the_repeat_ties_nothing() {
    let question = json!({"proof": "Habit is the fly-wheel of society", "kind": "short",
        "question": "What keeps people in their places?", "answer": "A flywheel", "wrong": []});
    let further = Ok(json!({ "questions": [question] }).to_string());
    let fault = Ok(json!({"why": "", "fault": "vague"}).to_string());
    let [first, ..] = good();
    let last = [first, further, fault, nothing()];
    let replies = unanswered().into_iter().chain(last);
    let model = Arc::new(ScriptedModel::saying(replies));
    let app = App::with_marks_at(&model, &[&[FIRST_SENTENCE]]).await;
    let held = holds(&app, 900, 0, FIRST_SENTENCE).await;
    ends(&app, held, None, [1, 1, 0, 1]).await;
    assert_eq!(model.calls(), 7, "the second look was asked");
}

/// A wish that was cut off after the first try of every mark.
async fn cut_before_the_second_try() -> (App, QuestionId) {
    let [_, fades, sleep] = good();
    let first = that_one().into_iter().chain([fades, sleep]);
    let stopping = Arc::new(ScriptedModel::silent_after(first).agreeing());
    let app = App::new(&stopping).await;
    let held = holds(&app, 900, 0, FIRST_SENTENCE).await;
    app.start().await;
    app.is_cut().await;
    (app, held)
}

#[tokio::test]
async fn a_mark_tied_before_the_program_was_killed_is_not_asked_again() {
    let (mut app, held) = cut_before_the_second_try().await;
    let (learner, first) = (scope(1), app.made.marks[0]);
    let tied = app.made.store.tie_mark(&learner, held, first).await;
    assert!(tied.expect("tied, and killed before the job heard of it"));
    let silent = agreeing([]);
    app.restart(&silent).await;
    app.finishes([3, 3, 3, 0]).await;
    assert_eq!(silent.writes().len(), 0);
    assert_eq!(app.made.store.jobs(&learner).await.expect("jobs").len(), 1);
}

#[tokio::test]
async fn a_mark_removed_while_it_is_written_about_is_not_tied() {
    let (mut app, held) = cut_before_the_second_try().await;
    let model = Arc::new(ScriptedModel::held(that_one()).agreeing());
    app.restart(&model).await;
    app.runs_while_the_first_is_removed(&model).await;
    assert_eq!(named_by(&app, held).await, None);
}
