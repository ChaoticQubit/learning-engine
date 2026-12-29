use contract::{Ask, Grade, Help, StudyCard, StudyCards, Timestamp};
use ui::{Action, Event, Given, ask_text, new_id, waiting, when};

use crate::fake::verdict;
use crate::session::{session, text, typed};

#[test]
fn a_key_becomes_the_event_it_asks_for() {
    let id = new_id();
    let event = |action| Event::of(action, id, Help::Used, 40);
    let reply = |given| Event::Reply {
        id,
        given,
        help: Help::Used,
        taken_ms: 40,
    };
    let judge = Event::Judge {
        id,
        knew: false,
        taken_ms: 40,
    };
    assert_eq!(event(Action::Choose(1)), reply(Given::Option(1)));
    assert_eq!(event(Action::Unknown), reply(Given::Unknown));
    assert_eq!(event(Action::Judge(false)), judge);
    assert_eq!(event(Action::Skip), Event::Skip);
    assert_eq!(event(Action::Next), Event::Next);
}

#[test]
fn today_says_how_many_wait() {
    let card = StudyCard {
        question: new_id(),
        book: None,
        ask: typed(),
    };
    let line = |count, left_out| {
        waiting(&StudyCards {
            cards: vec![card.clone(); count],
            left_out,
        })
    };
    assert_eq!(line(0, 0), "Nothing is due.");
    assert_eq!(line(1, 0), "1 question waits.");
    assert_eq!(line(7, 0), "7 questions wait.");
    assert_eq!(line(200, 0), "200 or more questions wait.");
    assert_eq!(line(2, 1), "2 questions wait. 1 cannot be read.");
}

#[test]
fn the_next_time_is_said_from_now() {
    let minute = 60_000;
    for (away, said) in [
        (-minute, "due now"),
        (30_000, "in 1 minute"),
        (90 * minute, "in 2 hours"),
        (60 * minute, "in 1 hour"),
        (24 * 60 * minute, "in 1 day"),
        (50 * 60 * minute, "in 3 days"),
    ] {
        let due = Timestamp::from_millis(1000 + away);
        assert_eq!(when(Some(due), 1000), said, "{away}");
    }
    assert_eq!(when(None, 0), "not scheduled");
}

#[test]
fn a_question_is_named_by_what_it_asks() {
    let gap = Ask::Cloze {
        before: "The ".to_owned(),
        after: " wheel.".to_owned(),
    };
    assert_eq!(ask_text(&gap), "The ____ wheel.");
    assert_eq!(ask_text(&typed()), "Capital of France?");
}

#[test]
fn the_end_shows_each_card_with_how_it_went() {
    let asked = session([typed(), typed()]).step(text(1, "Paris"));
    let answered = asked.step(Event::Answered {
        id: crate::session::id(1),
        result: Ok(verdict(Grade::Good)),
    });
    let next = answered.step(Event::Next);

    let results: Vec<_> = next
        .results()
        .map(|(card, end)| (card.question, end.grade))
        .collect();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].1, Some(Grade::Good));
}
