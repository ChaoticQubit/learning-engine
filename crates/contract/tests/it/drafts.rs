use contract::{
    CharRange, DraftQuestions, DraftsRequest, ModelState, PageIndex, QuestionKind, Wanted,
    WantedError,
};
use pinned::{pinned, refusal};

fn wanted() -> Wanted {
    let kinds = vec![
        QuestionKind::Typed,
        QuestionKind::Blank,
        QuestionKind::Choice,
    ];
    Wanted::new(kinds, 5).expect("a fair wish")
}

const WANTED: &str = r#"{"kinds":["typed","blank","choice"],"count":5}"#;

#[test]
fn drafts_messages_are_pinned() {
    pinned(wanted(), WANTED);
    let request = DraftsRequest {
        page: PageIndex::new(2),
        range: CharRange::new(0, 9).expect("a range"),
        wanted: wanted(),
    };
    let json = format!(r#"{{"page":2,"range":{{"start":0,"end":9}},"wanted":{WANTED}}}"#);
    pinned(request, &json);
    let none = DraftQuestions {
        questions: Vec::new(),
    };
    pinned(none, r#"{"questions":[]}"#);
}

#[test]
fn a_wish_names_one_to_five_questions_of_some_kind() {
    let typed = vec![QuestionKind::Typed];
    assert_eq!(Wanted::new(Vec::new(), 1), Err(WantedError::NoKind));
    assert_eq!(Wanted::new(typed.clone(), 0), Err(WantedError::Count));
    assert_eq!(Wanted::new(typed.clone(), 6), Err(WantedError::Count));
    let twice = vec![QuestionKind::Typed, QuestionKind::Typed];
    assert_eq!(Wanted::new(twice, 2), Err(WantedError::Repeated));
    let made = Wanted::new(typed, 1).expect("one typed question");
    assert_eq!(
        (made.kinds(), made.count()),
        (&[QuestionKind::Typed][..], 1)
    );
    let message = refusal::<Wanted>(r#"{"kinds":["typed"],"count":9}"#);
    assert!(message.contains("1 to 5"));
    refusal::<Wanted>(r#"{"kinds":["essay"],"count":1}"#);
    refusal::<Wanted>(r#"{"kinds":["typed"],"count":1,"more":true}"#);
}

#[test]
fn whether_a_model_is_there_is_pinned() {
    pinned(ModelState { ready: true }, r#"{"ready":true}"#);
}
