use contract::{
    AnswerId, Ask, BookId, CharRange, Grade, Help, Judgement, PageIndex, QuestionId, Quote, Reply,
    StudyCard, StudyCards, Timestamp, Verdict,
};
use pinned::{A, B, C, pinned, refusal, uuid};

#[test]
fn every_way_of_asking_is_tagged_with_its_format() {
    let choice = Ask::Choice {
        prompt: "p".into(),
        options: vec!["a".into(), "b".into()],
    };
    pinned(
        choice,
        r#"{"format":"choice","prompt":"p","options":["a","b"]}"#,
    );
    let cloze = Ask::Cloze {
        before: "a".into(),
        after: "b".into(),
    };
    pinned(cloze, r#"{"format":"cloze","before":"a","after":"b"}"#);
    let typed = Ask::Typed { prompt: "p".into() };
    pinned(typed, r#"{"format":"typed","prompt":"p"}"#);
}

#[test]
fn help_is_a_plain_word() {
    pinned(Help::None, r#""none""#);
    pinned(Help::Used, r#""used""#);
}

#[test]
fn a_card_holds_the_question_the_book_and_what_to_ask() {
    let card = StudyCard {
        question: QuestionId::from_uuid(uuid(A)),
        book: Some(BookId::from_uuid(uuid(B))),
        ask: Ask::Typed { prompt: "p".into() },
    };
    let json =
        format!(r#"{{"question":"{A}","book":"{B}","ask":{{"format":"typed","prompt":"p"}}}}"#);
    pinned(card.clone(), &json);
    let json =
        format!(r#"{{"question":"{A}","book":null,"ask":{{"format":"typed","prompt":"p"}}}}"#);
    pinned(StudyCard { book: None, ..card }, &json);
}

#[test]
fn the_cards_of_a_session_say_how_many_were_left_out() {
    let cards = StudyCards {
        cards: Vec::new(),
        left_out: 2,
    };
    pinned(cards, r#"{"cards":[],"left_out":2}"#);
}

#[test]
fn a_reply_refuses_a_field_it_does_not_know() {
    let reply = Reply {
        id: AnswerId::from_uuid(uuid(A)),
        question: QuestionId::from_uuid(uuid(B)),
        text: "t".into(),
        help: Help::Used,
        taken_ms: 1200,
    };
    let json =
        format!(r#"{{"id":"{A}","question":"{B}","text":"t","help":"used","taken_ms":1200}}"#);
    pinned(reply, &json);
    let more = json.replace("1200}", r#"1200,"at":0}"#);
    assert!(refusal::<Reply>(&more).contains("unknown field `at`"));
}

#[test]
fn a_judgement_refuses_a_field_it_does_not_know() {
    let judgement = Judgement {
        id: AnswerId::from_uuid(uuid(A)),
        question: QuestionId::from_uuid(uuid(B)),
        answer: AnswerId::from_uuid(uuid(C)),
        knew: true,
        taken_ms: 900,
    };
    let json =
        format!(r#"{{"id":"{A}","question":"{B}","answer":"{C}","knew":true,"taken_ms":900}}"#);
    pinned(judgement, &json);
    let more = json.replace("900}", r#"900,"grade":"good"}"#);
    assert!(refusal::<Judgement>(&more).contains("unknown field `grade`"));
}

#[test]
fn a_verdict_shows_the_solution_with_its_source() {
    let quote = Quote {
        text: "q".into(),
        page: PageIndex::new(3),
        range: CharRange::new(0, 1).unwrap(),
        boxes: Vec::new(),
    };
    let verdict = Verdict {
        grade: Grade::Good,
        solution: "s".into(),
        quotes: vec![quote],
        book: Some(BookId::from_uuid(uuid(C))),
        due: Some(Timestamp::from_millis(60_000)),
        needs_rewrite: false,
        reading: None,
        right_guess: false,
    };
    let quoted = r#"{"text":"q","page":3,"range":{"start":0,"end":1},"boxes":[]}"#;
    let json = format!(
        r#"{{"grade":"good","solution":"s","quotes":[{quoted}],"book":"{C}","due":60000,"needs_rewrite":false}}"#
    );
    pinned(verdict.clone(), &json);
    let bare = Verdict {
        grade: Grade::Unsure,
        quotes: Vec::new(),
        book: None,
        due: None,
        needs_rewrite: true,
        ..verdict
    };
    let json = r#"{"grade":"unsure","solution":"s","quotes":[],"book":null,"due":null,"needs_rewrite":true}"#;
    pinned(bare, json);
}

#[test]
fn a_right_guess_is_said_and_left_out_when_it_is_not_one() {
    let plain = r#"{"grade":"again","solution":"s","quotes":[],"book":null,"due":null,"needs_rewrite":false}"#;
    let verdict = Verdict {
        grade: Grade::Again,
        solution: "s".into(),
        quotes: Vec::new(),
        book: None,
        due: None,
        needs_rewrite: false,
        reading: None,
        right_guess: false,
    };
    pinned(verdict.clone(), plain);
    let guess = Verdict {
        right_guess: true,
        ..verdict
    };
    pinned(
        guess,
        &plain.replace("false}", r#"false,"right_guess":true}"#),
    );
}
