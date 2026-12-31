use contract::{Ask, Grade, Help, Verdict};
use ui::{Event, Given, Light, Mood, Session, Tone, marked_line};

use crate::fake::verdict;
use crate::session::{choice, id, session, typed};

fn right_guess() -> Verdict {
    Verdict {
        right_guess: true,
        ..verdict(Grade::Again)
    }
}

fn guessed(ask: Ask, given: Given, result: Verdict) -> Session {
    let sent = session([ask]).step(Event::Reply {
        id: id(1),
        given,
        help: Help::Used,
        taken_ms: 1,
    });
    sent.step(Event::Answered {
        id: id(1),
        result: Ok(result),
    })
}

#[test]
fn a_right_guess_has_a_tone_of_its_own() {
    let tone = Tone::of(&right_guess());
    assert_eq!(tone.title(), "Right, but a guess");
    assert_eq!(tone.class(), "guessed");
    assert_eq!((tone.light(), tone.mood()), (Light::Out, Mood::Idle));
    assert_eq!(marked_line(tone), "Lucky step. We come back.");
}

#[test]
fn a_right_guess_cannot_be_overruled_or_conceded() {
    let paris = Given::Text("Paris".to_owned());
    for (ask, given) in [(typed(), paris), (choice(), Given::Option(1))] {
        let shown = guessed(ask, given, right_guess());
        assert!(!shown.can_overrule(), "{shown:?}");
        assert!(!shown.can_concede(), "{shown:?}");
    }
}

#[test]
fn the_end_counts_a_right_guess_apart_from_what_was_not_right() {
    let paris = Given::Text("Paris".to_owned());
    let done = guessed(typed(), paris, right_guess()).step(Event::Next);
    assert_eq!((done.guessed(), done.not_right()), (1, 0));
    assert!(done.outcomes()[0].guessed);
    assert_eq!(done.count(Some(Grade::Good)), 0);

    let nice = Given::Text("Nice".to_owned());
    let done = guessed(typed(), nice, verdict(Grade::Again)).step(Event::Next);
    assert_eq!((done.guessed(), done.not_right()), (0, 1));
}

#[test]
fn keeping_a_guess_the_ai_found_right_does_not_keep_it_as_wrong() {
    assert_eq!(Tone::of(&right_guess()).kept(), "Keep it as right");
    let cases = [
        (verdict(Grade::Good), "Keep it as right"),
        (verdict(Grade::Again), "Keep it as wrong"),
    ];
    for (shown, label) in cases {
        assert_eq!(Tone::of(&shown).kept(), label);
    }
}
