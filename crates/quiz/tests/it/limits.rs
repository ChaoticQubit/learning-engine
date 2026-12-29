use std::time::{Duration, Instant};

use contract::{Grade, Help};
use quiz::{Quiz, QuizError};

use crate::{cloze, grade, typed};

const LONGEST_ANSWER: usize = 200;
const LONGEST_REPLY: usize = 2000;

#[test]
fn an_answer_has_a_lower_limit_than_a_reply() {
    let longest = "\u{e9}".repeat(LONGEST_ANSWER);
    let long = "\u{e9}".repeat(LONGEST_ANSWER + 1);
    let padded = format!("a{}", " ".repeat(LONGEST_ANSWER));
    assert!(cloze(&[&longest], &["b"]).is_ok());
    assert!(typed(&["b"], &[&longest]).is_ok());
    for text in [&long, &padded] {
        let refused = [
            (cloze(&[text], &[]).err(), "accepted"),
            (typed(&["a"], &[text]).err(), "wrong"),
        ];
        for (error, field) in refused {
            assert_eq!(error, Some(QuizError::TooLong(field, LONGEST_ANSWER)));
            let message = format!("{field} is longer than 200 characters");
            assert_eq!(error.map(|error| error.to_string()), Some(message));
        }
    }
}

/// Signs that cleaning writes out as more letters or words make the most work.
/// The fastest of a few runs counts, as a busy computer slows single ones.
#[test]
fn keeps_the_check_of_a_question_cheap() {
    let hardest = [
        ("\u{fdfa} ", "\u{fdfa} "),
        ("\u{fdfa}", "\u{fdfa}"),
        ("\u{fb03}\u{fb02} ", "\u{fb03}\u{fb01} "),
    ];
    for (answer, reply) in hardest {
        let run = |_| {
            let start = Instant::now();
            check_and_grade(answer, reply);
            start.elapsed()
        };
        let fastest = (0..5).map(run).min().expect("five runs");
        assert!(fastest < Duration::from_secs(2), "{fastest:?}");
    }
}

fn check_and_grade(answer: &str, reply: &str) {
    let filled = |unit: &str, length: usize, end: &str| {
        let body = unit.chars().cycle().take(length - end.len());
        body.chain(end.chars()).collect::<String>()
    };
    let accepted = filled(answer, LONGEST_ANSWER, "zz");
    let wrong = filled(answer, LONGEST_ANSWER, "qq");
    let made = typed(&[accepted.as_str(); 20], &[wrong.as_str(); 20]);
    let quiz = Quiz::Typed(made.expect("the longest answers are allowed"));
    let reply = filled(reply, LONGEST_REPLY, "");
    assert_eq!(grade(&quiz, &reply, Help::None), Grade::Unsure);
}
