use contract::Content;
use feature_drafts::{Asked, Dropped, Form, sift};
use quiz::QuizError;
use serde_json::{Value, json};

use crate::scripted::{
    EVERY_FORM, PASSAGE, contents, drafted, good, quote, reply, scripted, typed, wish,
};

fn sifted(forms: &[Form], json: &str) -> Option<Vec<Result<Content, Dropped>>> {
    let asked = Asked {
        passage: PASSAGE,
        forms,
        coin: &|| true,
    };
    sift(asked, json)
}

fn why(questions: &[Value]) -> Vec<Option<Dropped>> {
    let json = reply(questions).expect("a reply");
    let kept = sifted(&EVERY_FORM, &json).expect("the asked shape");
    kept.into_iter().map(Result::err).collect()
}

fn with(field: &str, value: Value) -> Value {
    let mut question = good();
    question[field] = value;
    question
}

#[test]
fn a_proof_the_passage_does_not_hold_drops_the_draft() {
    for proof in [
        "the enormous fly-wheel of science",
        "the enormous flywheels of society",
        "habit is the engine of society",
    ] {
        let dropped = why(&[with("proof", json!(proof))]);
        assert_eq!(dropped, [Some(Dropped::ProofMissing)], "{proof}");
    }
    for proof in [
        "the enormous fly-wheel of society,",
        "\"its most precious conservative agent.\"",
    ] {
        assert_eq!(why(&[with("proof", json!(proof))]), [None], "{proof}");
    }
    for proof in ["", "Habit is", "society"] {
        let dropped = why(&[with("proof", json!(proof))]);
        assert_eq!(dropped, [Some(Dropped::ProofTooShort)], "{proof}");
    }
}

#[test]
fn a_question_that_points_at_the_text_is_dropped() {
    for question in [
        "According to the passage, what is the fly-wheel?",
        "What does the passage call the fly-wheel?",
        "What does the author call the fly-wheel?",
        "What, in the text, is the fly-wheel?",
        "According to the text, what is the fly-wheel?",
        "What does the text call the fly-wheel?",
        "In the provided text, what is the fly-wheel?",
        "What is the fly-wheel in this passage?",
        "In the author's view, what is the fly-wheel?",
        "According to the page, what is the fly-wheel?",
        "What is the fly-wheel on this page?",
    ] {
        let dropped = why(&[with("question", json!(question))]);
        assert_eq!(dropped, [Some(Dropped::PointsAtText)], "{question}");
    }
}

#[test]
fn a_question_that_names_whom_or_what_it_goes_by_stays() {
    for question in [
        "According to Newton's first law, what keeps a body moving?",
        "What is the fly-wheel of society according to William James?",
    ] {
        let kept = why(&[with("question", json!(question))]);
        assert_eq!(kept, [None], "{question}");
    }
}

#[test]
fn an_answer_that_stands_in_its_question_is_dropped() {
    let typed = typed("Is habit the fly-wheel of society?", "Habit");
    let blank = json!({
        "proof": "the enormous fly-wheel of society",
        "kind": "blank",
        "question": "Habit is the ___, and habit never sleeps.",
        "answer": "habit",
        "wrong": [],
    });
    let expected = Some(Dropped::AnswerInQuestion);
    assert_eq!(why(&[typed, blank]), [expected.clone(), expected]);
}

#[test]
fn the_same_question_twice_is_kept_once() {
    let again = with(
        "question",
        json!("what does James call the fly-wheel of society"),
    );
    assert_eq!(why(&[good(), again]), [None, Some(Dropped::Repeated)]);
}

#[test]
fn questions_that_differ_only_in_a_sign_are_no_repeat() {
    let sum = with("question", json!("What is 2 + 2?"));
    let difference = with("question", json!("What is 2 - 2?"));
    let again = with("question", json!("what is  2 + 2"));
    assert_eq!(
        why(&[sum, difference, again]),
        [None, None, Some(Dropped::Repeated)]
    );
}

#[test]
fn a_formula_written_like_no_is_an_answer() {
    let chosen = |answer: &str, wrong: [&str; 2]| {
        let mut choice = with("answer", json!(answer));
        choice["kind"] = json!("single_choice");
        choice["wrong"] = json!(wrong);
        why(&[choice]).remove(0)
    };
    assert_eq!(chosen("NO", ["CO2", "H2O"]), None);
    let dropped = Some(Dropped::YesOrNo);
    assert_eq!(chosen("NO", ["YES", "MAYBE"]), dropped);
    assert_eq!(chosen("No", ["CO2", "H2O"]), dropped);
    assert_eq!(chosen("YES", ["CO2", "H2O"]), dropped);
}

fn truth(falsely: &str, rightly: &str) -> Value {
    let mut truth = with("question", json!(falsely));
    truth["kind"] = json!("true_false");
    truth["answer"] = json!(rightly);
    truth
}

#[test]
fn a_true_or_false_without_one_of_its_statements_is_dropped() {
    let said = "Habit keeps society going.";
    for empty in ["", "  ", "."] {
        let blank = |field| Some(Dropped::Refused(QuizError::Blank(field)));
        let dropped = why(&[truth(empty, said), truth(said, empty)]);
        assert_eq!(dropped, [blank("question"), blank("answer")], "{empty:?}");
    }
}

#[test]
fn a_true_or_false_that_shares_a_statement_is_a_repeat() {
    let rightly = "Habit keeps society going.";
    let first = truth("Habit stops society.", rightly);
    let again = truth("Habit ruins society.", "habit keeps  society going");
    let turned = truth("Habit stops society.", "Habit drives society.");
    let other = truth("Habit is rare.", "Habit is common.");
    let repeated = Some(Dropped::Repeated);
    assert_eq!(
        why(&[first, again, turned, other]),
        [None, repeated.clone(), repeated, None]
    );
}

#[test]
fn a_blank_with_a_longer_gap_is_a_repeat() {
    let blank = |gap: &str| {
        let mut blank = with("question", json!(format!("Habit keeps us within {gap}.")));
        blank["kind"] = json!("blank");
        blank["answer"] = json!("the bounds of ordinance");
        blank
    };
    assert_eq!(
        why(&[blank("___"), blank("_______")]),
        [None, Some(Dropped::Repeated)]
    );
}

#[test]
fn a_blank_needs_exactly_one_gap() {
    for question in ["Habit keeps us in bounds.", "___ keeps us in ___."] {
        let mut blank = with("question", json!(question));
        blank["kind"] = json!("blank");
        blank["answer"] = json!("ordinance");
        assert_eq!(why(&[blank]), [Some(Dropped::NoGap)], "{question}");
    }
}

#[test]
fn a_gap_drawn_longer_than_three_marks_is_still_one_gap() {
    let mut blank = with(
        "question",
        json!("Habit keeps us within the bounds of _______."),
    );
    blank["kind"] = json!("blank");
    blank["answer"] = json!("ordinance");
    let json = reply(&[blank]).expect("a reply");
    let sifted = sifted(&EVERY_FORM, &json).expect("the asked shape");
    let [Ok(Content::Cloze(cloze))] = &sifted[..] else {
        panic!("one blank is kept, not {sifted:?}")
    };
    let around = (cloze.before.as_str(), cloze.after.as_str());
    assert_eq!(around, ("Habit keeps us within the bounds of ", "."));
}

#[test]
fn a_field_of_more_than_one_line_is_dropped_and_not_trimmed() {
    let talk = "Habit\n- The passage states this.";
    let mut choice = with("wrong", json!(["Law\n### Answer:"]));
    choice["kind"] = json!("single_choice");
    let drafts = [
        with("answer", json!(talk)),
        with("question", json!("What is the fly-wheel?\r(one blank)")),
        choice,
    ];
    for draft in drafts {
        assert_eq!(why(&[draft]), [Some(Dropped::NotOneLine)]);
    }
}

#[test]
fn what_the_quiz_refuses_is_dropped() {
    let long = with("answer", json!("a".repeat(201)));
    let mut alone = with("wrong", json!([]));
    alone["kind"] = json!("single_choice");
    let refused = why(&[long, alone]);
    assert_eq!(
        refused,
        [
            Some(Dropped::Refused(QuizError::TooLong("accepted", 200))),
            Some(Dropped::Refused(QuizError::Count {
                field: "options",
                min: 2,
                max: 8
            })),
        ]
    );
}

#[test]
fn a_kind_nobody_wanted_is_dropped_and_another_shape_is_no_reply() {
    let gaps = [Form::Gap];
    let json = reply(&[good()]).expect("a reply");
    let kept = sifted(&gaps, &json).expect("the asked shape");
    assert_eq!(kept, [Err(Dropped::NotAsked)]);
    assert_eq!(sifted(&gaps, "{}"), None);
    assert_eq!(sifted(&gaps, "not json"), None);
}

#[tokio::test]
async fn an_invented_quote_never_comes_back_however_often_it_is_said() {
    let invented = with("proof", json!("habit is the engine of all science"));
    let again = || reply(std::slice::from_ref(&invented));
    let model = scripted([again(), again(), again()]);
    let made = drafted(&model, &quote(PASSAGE), wish(1)).await;
    assert_eq!(made.map(contents), Ok(Vec::new()));
    assert_eq!(model.writes().len(), 3);
}
