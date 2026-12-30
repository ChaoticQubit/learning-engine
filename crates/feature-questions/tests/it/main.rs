mod failing_store;
mod marked;
mod replace;

use std::sync::Arc;

use contract::{
    BookId, BookQuestions, CharRange, Content, Memory, NewQuestion, Origin, PageIndex,
    QuestionCard, QuestionId, QuestionState, Quote, Scope, Timestamp, TypedContent,
};
use feature_questions::{Questions, QuestionsError, Refusal};
use gateway_store::{Question, StudyStore};
use quiz::{Quiz, QuizError};
use testkit::samples::answer;
use testkit::samples::{id, question, scope};
use testkit::{MemoryStore, run};

const SECRET: &str = "secret";

fn fresh() -> (Arc<MemoryStore>, Questions) {
    let store = Arc::new(MemoryStore::default());
    (store.clone(), Questions::new(store))
}

fn me() -> Scope {
    scope(1)
}

fn book() -> BookId {
    id(9)
}

fn typed(prompt: &str) -> Content {
    Content::Typed(TypedContent {
        prompt: prompt.into(),
        accepted: vec!["yes".into()],
        wrong: Vec::new(),
    })
}

fn every_format() -> [Content; 3] {
    [
        ("choice", r#"{"prompt":"p","options":["a","b"],"right":0}"#),
        (
            "cloze",
            r#"{"before":"a","after":"b","accepted":["c"],"wrong":[]}"#,
        ),
        ("typed", r#"{"prompt":"p","accepted":["yes"],"wrong":[]}"#),
    ]
    .map(|(format, json)| Content::from(&Quiz::read(format, json).expect("valid content")))
}

fn quote(text: &str) -> Quote {
    let page = PageIndex::new(0);
    let range = CharRange::new(0, 1).expect("one character");
    Quote {
        text: text.into(),
        page,
        range,
        boxes: Vec::new(),
    }
}

fn new(number: u128) -> NewQuestion {
    NewQuestion {
        id: id(number),
        book: book(),
        content: typed("p"),
        quotes: vec![quote("t")],
    }
}

fn card(new: NewQuestion, state: QuestionState) -> QuestionCard {
    QuestionCard {
        id: new.id,
        book: Some(new.book),
        content: new.content,
        quotes: new.quotes,
        origin: Origin::Book,
        state,
        mark: None,
    }
}

fn add(questions: &Questions, new: NewQuestion) -> Result<QuestionCard, QuestionsError> {
    run(questions.add(&me(), new))
}

fn listed(questions: &Questions) -> BookQuestions {
    run(questions.of_book(&me(), book())).expect("listed")
}

fn states(questions: &Questions) -> Vec<(QuestionId, QuestionState)> {
    let cards = listed(questions).cards;
    cards.iter().map(|card| (card.id, card.state)).collect()
}

fn asked(store: &MemoryStore) -> Vec<QuestionId> {
    let due = run(store.due(&me(), Timestamp::from_millis(0), 10)).expect("due");
    due.iter().map(|question| question.id).collect()
}

/// Saves a question the way another feature would, past every check.
fn seed(store: &MemoryStore, number: u128, content: &str, state: QuestionState) {
    let seeded = Question {
        book: Some(book()),
        format: "typed".into(),
        content: content.into(),
        state,
        ..question(number)
    };
    run(store.add_questions(&me(), &[seeded], &[])).expect("seeded");
}

#[test]
fn a_question_of_every_format_is_added_as_active_and_listed() {
    let (store, questions) = fresh();
    let mut expected = Vec::new();
    for (number, content) in (1..).zip(every_format()) {
        let new = NewQuestion {
            content,
            ..new(number)
        };
        let added = add(&questions, new.clone()).expect("added");
        assert_eq!(added, card(new, QuestionState::Active));
        expected.push(added);
    }
    assert_eq!(listed(&questions).cards, expected);
    assert_eq!(listed(&questions).unreadable, 0);
    assert_eq!(asked(&store), [id(1), id(2), id(3)]);
}

#[test]
fn adding_twice_changes_nothing_and_tells_the_saved_state() {
    let (_, questions) = fresh();
    let first = add(&questions, new(1)).expect("added");
    assert_eq!(add(&questions, new(1)), Ok(first));
    assert_eq!(listed(&questions).cards.len(), 1);
    run(questions.reject(&me(), id(1))).expect("rejected");
    let again = add(&questions, new(1)).expect("repeat");
    assert_eq!(again.state, QuestionState::Rejected);
}

#[test]
fn content_that_breaks_a_rule_is_refused_and_not_saved() {
    let (_, questions) = fresh();
    let bad = NewQuestion {
        content: typed(" "),
        ..new(1)
    };
    let error = add(&questions, bad).expect_err("blank prompt");
    assert_eq!(
        error,
        QuestionsError::BadContent(QuizError::Blank("prompt"))
    );
    assert_eq!(listed(&questions).cards, []);
}

#[test]
fn five_quotes_are_accepted_and_six_or_a_blank_one_are_refused() {
    let (_, questions) = fresh();
    let with = |number, quotes| NewQuestion {
        quotes,
        ..new(number)
    };
    add(&questions, with(1, vec![quote("t"); 5])).expect("five quotes");
    add(&questions, with(2, Vec::new())).expect("no quote");
    let six = add(&questions, with(3, vec![quote(SECRET); 6]));
    assert_eq!(six, Err(QuestionsError::Refused(Refusal::TooManyQuotes)));
    let blank = add(&questions, with(4, vec![quote("t"), quote(" \n")]));
    assert_eq!(blank, Err(QuestionsError::Refused(Refusal::BlankQuote)));
    assert_eq!(listed(&questions).cards.len(), 2);
}

#[test]
fn an_id_that_holds_something_else_is_refused() {
    let (_, questions) = fresh();
    add(&questions, new(1)).expect("added");
    let other = NewQuestion {
        content: typed(SECRET),
        ..new(1)
    };
    let in_use = Err(QuestionsError::Refused(Refusal::IdInUse));
    assert_eq!(add(&questions, other), in_use);
    assert_eq!(run(questions.add(&scope(2), new(1))), in_use);
}

#[test]
fn accept_makes_a_draft_or_a_suspended_question_active() {
    let (store, questions) = fresh();
    let content = r#"{"prompt":"p","accepted":["yes"],"wrong":[]}"#;
    seed(&store, 1, content, QuestionState::Draft);
    seed(&store, 2, content, QuestionState::Suspended);
    seed(&store, 3, content, QuestionState::Active);
    for number in [1, 2, 3, 1] {
        run(questions.accept(&me(), id(number))).expect("accepted");
    }
    assert_eq!(asked(&store), [id(1), id(2), id(3)]);
}

#[test]
fn a_rejected_question_is_not_asked_and_cannot_be_accepted() {
    let (store, questions) = fresh();
    add(&questions, new(1)).expect("added");
    run(questions.reject(&me(), id(1))).expect("rejected");
    run(questions.reject(&me(), id(1))).expect("repeat");
    let refused = run(questions.accept(&me(), id(1)));
    assert_eq!(refused, Err(QuestionsError::Refused(Refusal::Rejected)));
    assert_eq!(states(&questions), [(id(1), QuestionState::Rejected)]);
    assert_eq!(asked(&store), []);
}

#[test]
fn a_question_nobody_or_another_learner_has_is_not_found() {
    let (_, questions) = fresh();
    add(&questions, new(1)).expect("added");
    let not_found = Err(QuestionsError::NotFound);
    for (learner, number) in [(scope(2), 1), (me(), 2)] {
        assert_eq!(run(questions.accept(&learner, id(number))), not_found);
        assert_eq!(run(questions.reject(&learner, id(number))), not_found);
    }
    let theirs = run(questions.of_book(&scope(2), book())).expect("listed");
    assert_eq!(theirs.cards, []);
    assert_eq!(states(&questions), [(id(1), QuestionState::Active)]);
}

#[test]
fn a_broken_question_is_counted_and_can_still_be_rejected() {
    let (store, questions) = fresh();
    seed(&store, 1, SECRET, QuestionState::Draft);
    add(&questions, new(2)).expect("added");
    let found = listed(&questions);
    assert_eq!(found.unreadable, 1);
    assert_eq!(found.cards, [card(new(2), QuestionState::Active)]);
    run(questions.reject(&me(), id(1))).expect("rejected");
}

#[test]
fn no_error_repeats_the_text_of_a_question() {
    let (_, questions) = fresh();
    add(&questions, new(1)).expect("added");
    let quoted = |number, content, quotes| NewQuestion {
        content,
        quotes,
        ..new(number)
    };
    let secret = vec![quote(SECRET)];
    let blank_answer = Content::Typed(TypedContent {
        prompt: SECRET.into(),
        accepted: vec![" ".into()],
        wrong: Vec::new(),
    });
    let refused = [
        quoted(2, typed(SECRET), vec![quote(SECRET); 6]),
        quoted(2, typed(SECRET), vec![quote(SECRET), quote(" ")]),
        quoted(1, typed(SECRET), secret.clone()),
        quoted(2, blank_answer, secret),
    ];
    for new in refused {
        let error = add(&questions, new).expect_err("refused");
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains(SECRET), "{shown}");
    }
}

#[test]
fn a_removed_question_is_taken_back_and_asked_again() {
    let (store, questions) = fresh();
    add(&questions, new(5)).expect("added");
    run(questions.reject(&me(), id(5))).expect("rejected");

    run(questions.restore(&me(), id(5))).expect("restored");
    run(questions.restore(&me(), id(5))).expect("a second time");

    assert_eq!(states(&questions), [(id(5), QuestionState::Active)]);
    assert_eq!(asked(&store), [id(5)]);
    let kept = run(questions.accept(&me(), id(5)));
    assert_eq!(kept, Ok(()));
}

#[test]
fn taking_back_keeps_what_the_learner_remembers() {
    let (store, questions) = fresh();
    add(&questions, new(5)).expect("added");
    let memory = Memory::new(3.0, 4.0, Timestamp::from_millis(-1)).expect("a memory");
    run(store.record_answer(&me(), &answer(1, id(5)), Some(memory))).expect("answered");
    run(questions.reject(&me(), id(5))).expect("rejected");
    assert_eq!(asked(&store), []);

    run(questions.restore(&me(), id(5))).expect("restored");

    assert_eq!(run(store.memory(&me(), id(5))), Ok(Some(memory)));
    assert_eq!(asked(&store), [id(5)]);
}

#[test]
fn only_a_removed_question_changes_when_taken_back() {
    let (store, questions) = fresh();
    let parked = [
        (id(1), QuestionState::Draft),
        (id(2), QuestionState::Suspended),
    ];
    for (number, (question, state)) in (1..).zip(parked) {
        let content = r#"{"prompt":"p","accepted":["yes"],"wrong":[]}"#;
        seed(&store, number, content, state);
        run(questions.restore(&me(), question)).expect("no error");
    }
    assert_eq!(states(&questions), parked);
}

#[test]
fn an_unknown_question_cannot_be_taken_back() {
    let (_store, questions) = fresh();
    add(&questions, new(5)).expect("added");
    for (who, number) in [(scope(2), 5), (me(), 9)] {
        let refused = run(questions.restore(&who, id(number)));
        assert_eq!(refused, Err(QuestionsError::NotFound), "{number}");
    }
}
