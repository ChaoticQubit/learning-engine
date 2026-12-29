mod grading;
mod limits;

use std::fmt::Write;

use contract::{Ask, ChoiceContent, Content, Grade, Help};
use pinned::{pinned, refusal};
use quiz::{Choice, Cloze, Quiz, QuizError, Typed};

const CHOICE: &str = r#"{"prompt":"Capital of France?","options":["Paris","Lyon"],"right":0}"#;
const CLOZE: &str = r#"{"before":"Water taken into a sponge is","after":"at work.","accepted":["absorption","soaking up"],"wrong":["adsorption"]}"#;
const TYPED: &str =
    r#"{"prompt":"Which organelle makes ATP?","accepted":["mitochondria"],"wrong":["ribosome"]}"#;

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}

fn choice(prompt: &str, options: &[&str], right: usize) -> Result<Choice, QuizError> {
    Choice::new(prompt.into(), owned(options), right)
}

fn cloze(accepted: &[&str], wrong: &[&str]) -> Result<Cloze, QuizError> {
    Cloze::new("A".into(), "B".into(), owned(accepted), owned(wrong))
}

fn typed(accepted: &[&str], wrong: &[&str]) -> Result<Typed, QuizError> {
    Typed::new("Name it.".into(), owned(accepted), owned(wrong))
}

fn read(format: &str, content: &str) -> Quiz {
    Quiz::read(format, content).expect("valid content")
}

fn samples() -> [Quiz; 3] {
    [
        read("choice", CHOICE),
        read("cloze", CLOZE),
        read("typed", TYPED),
    ]
}

fn grade(quiz: &Quiz, reply: &str, help: Help) -> Grade {
    quiz.grade(reply, help).expect("reply is allowed")
}

#[test]
fn each_format_has_pinned_json() {
    pinned(
        choice("Capital of France?", &["Paris", "Lyon"], 0).unwrap(),
        CHOICE,
    );
    let sponge = Cloze::new(
        "Water taken into a sponge is".into(),
        "at work.".into(),
        owned(&["absorption", "soaking up"]),
        owned(&["adsorption"]),
    );
    pinned(sponge.unwrap(), CLOZE);
    let organelle = Typed::new(
        "Which organelle makes ATP?".into(),
        owned(&["mitochondria"]),
        owned(&["ribosome"]),
    );
    pinned(organelle.unwrap(), TYPED);
}

#[test]
fn a_quiz_reads_back_what_it_writes() {
    let names = ["choice", "cloze", "typed"];
    let contents = [CHOICE, CLOZE, TYPED];
    for ((quiz, name), content) in samples().into_iter().zip(names).zip(contents) {
        assert_eq!(quiz.format(), name);
        assert_eq!(quiz.content(), content);
        assert_eq!(Quiz::read(quiz.format(), &quiz.content()), Ok(quiz));
    }
}

#[test]
fn a_quiz_and_its_content_turn_into_each_other() {
    for quiz in samples() {
        let content = Content::from(&quiz);
        let tagged = serde_json::to_string(&content).unwrap();
        let stored = quiz.content().replacen('{', "", 1);
        assert_eq!(
            tagged,
            format!(r#"{{"format":"{}",{stored}"#, quiz.format())
        );
        assert_eq!(Quiz::try_from(content), Ok(quiz));
    }
}

#[test]
fn content_that_breaks_a_rule_makes_no_quiz() {
    let content = Content::Choice(ChoiceContent {
        prompt: "p".into(),
        options: owned(&["a", "b"]),
        right: 2,
    });
    assert_eq!(Quiz::try_from(content), Err(QuizError::RightOutOfRange));
}

#[test]
fn the_solution_is_the_right_option_or_the_first_accepted() {
    let solutions = samples().map(|quiz| quiz.solution().to_string());
    assert_eq!(solutions, ["Paris", "absorption", "mitochondria"]);
}

#[test]
fn ask_is_pinned_and_holds_no_answer() {
    let asked = [
        r#"{"format":"choice","prompt":"Capital of France?","options":["Paris","Lyon"]}"#,
        r#"{"format":"cloze","before":"Water taken into a sponge is","after":"at work."}"#,
        r#"{"format":"typed","prompt":"Which organelle makes ATP?"}"#,
    ];
    let answers: [&[&str]; 3] = [
        &["right"],
        &["absorption", "soaking up", "adsorption"],
        &["mitochondria", "ribosome"],
    ];
    for ((quiz, expected), hidden) in samples().iter().zip(asked).zip(answers) {
        let ask: Ask = quiz.ask();
        let json = serde_json::to_string(&ask).unwrap();
        assert_eq!(json, expected);
        assert!(hidden.iter().all(|text| !json.contains(text)), "{json}");
    }
}

#[test]
fn an_unknown_format_is_refused() {
    for name in ["", "Choice", "essay"] {
        assert_eq!(Quiz::read(name, CHOICE), Err(QuizError::UnknownFormat));
    }
}

#[test]
fn content_that_is_not_the_json_of_its_format_is_refused() {
    let cases = [
        ("choice", "not json"),
        ("choice", CLOZE),
        (
            "choice",
            r#"{"prompt":"p","options":["a","b"],"right":"secret"}"#,
        ),
        (
            "choice",
            r#"{"prompt":"p","options":["a","b"],"right":0,"secret":1}"#,
        ),
        ("cloze", r#"{"before":"a","after":"","accepted":["b"]}"#),
        (
            "cloze",
            r#"{"before":"a","after":"","accepted":["b"],"wrong":[],"secret":1}"#,
        ),
        ("typed", r#"{"prompt":"p","accepted":"secret","wrong":[]}"#),
        (
            "typed",
            r#"{"prompt":"p","accepted":["b"],"wrong":[],"secret":1}"#,
        ),
    ];
    for (format, content) in cases {
        let error = Quiz::read(format, content).expect_err(content);
        assert!(matches!(error, QuizError::Malformed { .. }), "{content}");
        assert!(!error.to_string().contains("secret"), "{error}");
        assert!(error.to_string().starts_with("content "), "{error}");
    }
}

#[test]
fn an_invalid_choice_is_refused() {
    let long = "é".repeat(2001);
    let nine = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    let count = QuizError::Count {
        field: "options",
        min: 2,
        max: 8,
    };
    let cases: [(Result<Choice, QuizError>, QuizError); 8] = [
        (choice("p", &["a"], 0), count),
        (choice("p", &nine, 0), count),
        (
            choice("p", &["Paris", " Paris "], 0),
            QuizError::RepeatedOption,
        ),
        (choice("p", &["a", "b"], 2), QuizError::RightOutOfRange),
        (choice(" \n", &["a", "b"], 0), QuizError::Blank("prompt")),
        (choice("p", &["a", " "], 0), QuizError::Blank("options")),
        (
            choice(&long, &["a", "b"], 0),
            QuizError::TooLong("prompt", 2000),
        ),
        (
            choice("p", &["a", &long], 0),
            QuizError::TooLong("options", 2000),
        ),
    ];
    for (made, error) in cases {
        assert_eq!(made, Err(error));
    }
}

#[test]
fn a_choice_at_its_limits_is_accepted() {
    let longest = "é".repeat(2000);
    let eight = ["a", "b", "c", "d", "e", "f", "g", "h"];
    assert!(choice(&longest, &["a", &longest], 1).is_ok());
    assert!(choice("p", &eight, 7).is_ok());
}

type Answered = fn(&[&str], &[&str]) -> Option<QuizError>;

const ANSWERED: [Answered; 2] = [
    |accepted, wrong| cloze(accepted, wrong).err(),
    |accepted, wrong| typed(accepted, wrong).err(),
];

#[test]
fn invalid_answers_are_refused() {
    let long = "a".repeat(2001);
    let many = ["a"; 21];
    let accepted = QuizError::Count {
        field: "accepted",
        min: 1,
        max: 20,
    };
    let wrong = QuizError::Count {
        field: "wrong",
        min: 0,
        max: 20,
    };
    let cases: [(&[&str], &[&str], QuizError); 8] = [
        (&[], &[], accepted),
        (&many, &[], accepted),
        (&["a"], &many, wrong),
        (&["a", "?"], &[], QuizError::NoWords("accepted")),
        (&["a"], &[" "], QuizError::NoWords("wrong")),
        (
            &["a", "Ice cream"],
            &["ice  cream."],
            QuizError::WrongIsAccepted,
        ),
        (&[&long], &[], QuizError::TooLong("accepted", 200)),
        (&["a"], &[&long], QuizError::TooLong("wrong", 200)),
    ];
    for (right, known, error) in cases {
        for made in ANSWERED {
            assert_eq!(made(right, known), Some(error), "{error}");
        }
    }
    assert!(cloze(&["a"; 20], &["b"; 20]).is_ok());
}

#[test]
fn a_cloze_needs_text_beside_its_gap_and_a_typed_one_a_prompt() {
    let made = |before: &str, after: &str| {
        Cloze::new(before.into(), after.into(), owned(&["a"]), vec![]).err()
    };
    let long = "a".repeat(2001);
    assert_eq!(made(" ", ""), Some(QuizError::NoContext));
    assert_eq!(made("x", ""), None);
    assert_eq!(made("", "x"), None);
    assert_eq!(made(&long, ""), Some(QuizError::TooLong("before", 2000)));
    assert_eq!(made("", &long), Some(QuizError::TooLong("after", 2000)));
    let asked = |prompt: &str| Typed::new(prompt.into(), owned(&["a"]), vec![]).err();
    assert_eq!(asked(" "), Some(QuizError::Blank("prompt")));
    assert_eq!(asked(&long), Some(QuizError::TooLong("prompt", 2000)));
}

#[test]
fn reading_checks_the_same_rules_as_making() {
    let cases = [
        (
            "choice",
            r#"{"prompt":"p","options":["a","b"],"right":2}"#,
            QuizError::RightOutOfRange,
        ),
        (
            "cloze",
            r#"{"before":"","after":"","accepted":["a"],"wrong":[]}"#,
            QuizError::NoContext,
        ),
        (
            "typed",
            r#"{"prompt":"p","accepted":["a"],"wrong":["a."]}"#,
            QuizError::WrongIsAccepted,
        ),
    ];
    for (format, content, error) in cases {
        assert_eq!(Quiz::read(format, content), Err(error));
    }
    assert!(refusal::<Choice>(cases[0].1).starts_with("right "));
    assert!(refusal::<Cloze>(cases[1].1).starts_with("before and after "));
    assert!(refusal::<Typed>(cases[2].1).starts_with("wrong "));
}

#[test]
fn every_error_names_its_field() {
    let errors = [
        (QuizError::UnknownFormat, "format "),
        (QuizError::Malformed { line: 1, column: 2 }, "content "),
        (QuizError::Blank("prompt"), "prompt "),
        (
            QuizError::TooLong("reply", 2000),
            "reply is longer than 2000 ",
        ),
        (QuizError::NoWords("wrong"), "wrong "),
        (QuizError::NoContext, "before and after "),
        (
            QuizError::Count {
                field: "options",
                min: 2,
                max: 8,
            },
            "options ",
        ),
        (QuizError::RepeatedOption, "options "),
        (QuizError::RightOutOfRange, "right "),
        (QuizError::WrongIsAccepted, "wrong "),
        (QuizError::NotAnOption, "reply "),
    ];
    for (error, start) in errors {
        let mut message = String::new();
        write!(message, "{error}").unwrap();
        assert!(message.starts_with(start), "{message}");
    }
}

#[test]
fn a_reply_that_is_too_long_is_an_error_and_a_blank_one_is_wrong() {
    let longest = "a".repeat(2000);
    let long = "a".repeat(2001);
    for quiz in samples() {
        for help in [Help::None, Help::Used] {
            let refused = quiz.grade(&long, help);
            assert_eq!(refused, Err(QuizError::TooLong("reply", 2000)));
            assert_eq!(grade(&quiz, "", help), Grade::Again);
            assert_eq!(grade(&quiz, " \n\t", help), Grade::Again);
        }
    }
    let [_, cloze, typed] = samples();
    assert_eq!(grade(&cloze, &longest, Help::None), Grade::Again);
    assert_eq!(grade(&typed, &longest, Help::None), Grade::Unsure);
}

#[test]
fn a_choice_reply_is_the_number_of_an_option() {
    let [quiz, ..] = samples();
    assert_eq!(grade(&quiz, "0", Help::None), Grade::Good);
    assert_eq!(grade(&quiz, "0", Help::Used), Grade::Again);
    assert_eq!(grade(&quiz, "1", Help::None), Grade::Again);
    for reply in [
        "2",
        "-1",
        "+0",
        "1.0",
        " 0",
        "Paris",
        "99999999999999999999999",
    ] {
        let refused = quiz.grade(reply, Help::None);
        assert_eq!(refused, Err(QuizError::NotAnOption), "{reply}");
    }
}

fn check_replies(quiz: &Quiz, cases: &[(&str, Grade, Grade)]) {
    for &(reply, alone, helped) in cases {
        assert_eq!(grade(quiz, reply, Help::None), alone, "{reply}");
        assert_eq!(grade(quiz, reply, Help::Used), helped, "{reply} with help");
    }
}

const RIGHT: (Grade, Grade) = (Grade::Good, Grade::Again);
const WRONG: (Grade, Grade) = (Grade::Again, Grade::Again);
const UNCLEAR: (Grade, Grade) = (Grade::Unsure, Grade::Again);

fn case(reply: &str, (alone, helped): (Grade, Grade)) -> (&str, Grade, Grade) {
    (reply, alone, helped)
}

#[test]
fn the_closer_of_two_look_alikes_decides() {
    for (right, wrong) in [("absorption", "adsorption"), ("adsorption", "absorption")] {
        let quiz = Quiz::Cloze(cloze(&[right], &[wrong]).unwrap());
        check_replies(&quiz, &[case(right, RIGHT), case(wrong, WRONG)]);
        check_replies(&quiz, &[case("asorption", UNCLEAR)]);
    }
    let quiz = Quiz::Cloze(cloze(&["absorption"], &["adsorption"]).unwrap());
    let cases = [
        case("Absorption.", RIGHT),
        case("absorbtion", UNCLEAR),
        case("adsorptin", UNCLEAR),
    ];
    check_replies(&quiz, &cases);
}

#[test]
fn a_reply_is_judged_by_the_closest_accepted_answer() {
    let accepted = ["mitochondria", "power house"];
    let cases = [
        case("Mitochondria", RIGHT),
        case("powerhouse", UNCLEAR),
        case("mitocondria", UNCLEAR),
        case("mitocondrai", UNCLEAR),
        case("ribosome", WRONG),
        case("?", WRONG),
    ];
    let quiz = Quiz::Cloze(cloze(&accepted, &["ribosome"]).unwrap());
    check_replies(&quiz, &cases);
    check_replies(&quiz, &[case("nucleus", WRONG), case("ribosme", WRONG)]);
    let quiz = Quiz::Typed(typed(&accepted, &["ribosome"]).unwrap());
    check_replies(&quiz, &cases);
    check_replies(&quiz, &[case("nucleus", UNCLEAR), case("ribosme", UNCLEAR)]);
}
