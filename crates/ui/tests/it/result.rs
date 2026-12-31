use contract::{Grade, Reading, Ruling, Timestamp, Verdict};
use ui::{Light, Mark, Mood, Tone, back, ended_line, marks, next_question};

fn verdict(grade: Grade, ruling: Option<Ruling>) -> Verdict {
    Verdict {
        grade,
        solution: "seven".to_owned(),
        quotes: Vec::new(),
        book: None,
        due: None,
        needs_rewrite: false,
        right_guess: false,
        reading: ruling.map(|ruling| Reading {
            ruling,
            reason: "You said why.".to_owned(),
        }),
    }
}

#[test]
fn partly_right_has_a_tone_of_its_own() {
    let partly = Tone::of(&verdict(Grade::Again, Some(Ruling::Partly)));
    assert_eq!(partly, Tone::Partly);
    assert_eq!(partly.title(), "Partly right");
    assert_eq!(partly.class(), "partly");
    assert_eq!(partly.light(), Light::Out);
    assert_eq!(partly.mood(), Mood::Idle);
}

#[test]
fn right_lights_the_lamp_and_cheers_wick() {
    let right = Tone::of(&verdict(Grade::Good, None));
    assert_eq!((right.title(), right.class()), ("Right", "good"));
    assert_eq!((right.light(), right.mood()), (Light::Lit, Mood::Glad));
}

#[test]
fn not_right_leaves_the_lamp_dark_and_wicks_ears_down() {
    let wrong = Tone::of(&verdict(Grade::Again, None));
    assert_eq!((wrong.title(), wrong.class()), ("Not right", "bad"));
    assert_eq!((wrong.light(), wrong.mood()), (Light::Out, Mood::Sad));
}

#[test]
fn the_right_option_and_the_one_taken_are_told_apart() {
    let options = ["one".to_owned(), "two".to_owned(), "three".to_owned()];
    assert_eq!(
        marks(&options, Some("two"), "one"),
        [Mark::Right, Mark::Yours, Mark::Rest]
    );
    assert_eq!(
        marks(&options, Some("one"), "one"),
        [Mark::Right, Mark::Rest, Mark::Rest]
    );
    assert_eq!(
        marks(&options, None, "three"),
        [Mark::Rest, Mark::Rest, Mark::Right]
    );
}

#[test]
fn when_a_question_comes_back_is_said_only_if_it_is_known() {
    let at = |millis| Some(Timestamp::from_millis(millis));
    assert_eq!(back(None, 0), None);
    assert_eq!(back(at(600_000), 0).as_deref(), Some("Back in 10 minutes"));
    assert_eq!(back(at(0), 5).as_deref(), Some("Back now"));
}

#[test]
fn a_time_that_is_not_known_is_left_out() {
    let at = |millis| Some(Timestamp::from_millis(millis));
    assert_eq!(ended_line("Not right", None, 0), "Not right");
    assert_eq!(
        ended_line("Not right", at(600_000), 0),
        "Not right, in 10 minutes"
    );
}

#[test]
fn the_end_says_when_the_next_question_comes() {
    let at = |millis| Some(Timestamp::from_millis(millis));
    let dues = [at(432_000_000), None, at(600_000)];
    assert_eq!(
        next_question(dues, 0).as_deref(),
        Some("The first comes back in 10 minutes.")
    );
    assert_eq!(next_question([None], 0), None);
}
