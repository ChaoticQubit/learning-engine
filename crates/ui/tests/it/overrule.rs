use contract::{Ask, Grade, Help, Verdict};
use ui::{BackendError, Event, Given, Phase, Session};

use crate::fake::{refused, verdict};
use crate::session::{choice, id, judges, says, session, text, typed};

fn answered(session: Session, number: u128, result: Result<Verdict, BackendError>) -> Session {
    session.step(Event::Answered {
        id: id(number),
        result,
    })
}

fn graded(ask: Ask, event: Event, grade: Grade) -> Session {
    answered(session([ask]).step(event), 1, Ok(verdict(grade)))
}

fn overrules(number: u128) -> Event {
    Event::Overrule {
        id: id(number),
        taken_ms: 300,
    }
}

fn marked_wrong() -> Session {
    graded(typed(), text(1, "Lyon"), Grade::Again)
}

#[test]
fn a_wrong_mark_on_own_words_can_be_overruled() {
    let wrong = marked_wrong();
    assert!(wrong.can_overrule());
    assert_eq!(wrong.said(), Some("Lyon"));

    let sending = wrong.step(overrules(2));
    let outgoing = sending.outgoing().map(ui::Outgoing::id);
    assert_eq!(outgoing, Some(id(2)));
    let right = answered(sending, 2, Ok(verdict(Grade::Good)));

    assert_eq!(right.phase(), &Phase::Shown(verdict(Grade::Good)));
    assert!(!right.can_overrule());
    assert_eq!(right.step(Event::Next).count(Some(Grade::Good)), 1);
}

#[test]
fn nothing_else_can_be_overruled() {
    let helped = Event::Reply {
        id: id(1),
        given: Given::Text("Lyon".to_owned()),
        help: Help::Used,
        taken_ms: 1,
    };
    let read = graded(typed(), text(1, "Lyon"), Grade::Unsure);
    let unsure = answered(read, 1, Err(refused())).step(Event::Amend);
    let judged = answered(unsure.step(judges(2, false)), 2, Ok(verdict(Grade::Again)));
    for session in [
        graded(typed(), text(1, "Paris"), Grade::Good),
        graded(typed(), says(1, Given::Unknown), Grade::Again),
        graded(typed(), helped, Grade::Again),
        graded(choice(), says(1, Given::Option(0)), Grade::Again),
        judged,
    ] {
        assert!(!session.can_overrule(), "{session:?}");
        assert_eq!(session.clone().step(overrules(3)), session);
    }
}

#[test]
fn an_overrule_that_fails_can_be_sent_again_or_given_up() {
    for why in [BackendError::NotThere, refused()] {
        let failed = answered(marked_wrong().step(overrules(2)), 2, Err(why));
        assert!(failed.can_amend());
        let kept = failed.clone().step(Event::Amend);
        assert_eq!(kept.phase(), &Phase::Shown(verdict(Grade::Again)));
        assert!(failed.step(Event::Retry).outgoing().is_some());
    }
}

#[test]
fn a_reply_is_only_taken_back_when_it_was_not_saved() {
    let sent = session([typed()]).step(text(1, "Lyon"));
    let lost = answered(sent.clone(), 1, Err(BackendError::NotThere));
    assert!(!lost.can_amend());
    assert!(answered(sent, 1, Err(refused())).can_amend());
}

#[test]
fn what_was_said_is_the_words_of_the_chosen_option() {
    let chosen = graded(choice(), says(1, Given::Option(0)), Grade::Again);
    assert_eq!(chosen.said(), Some("Lyon"));
    let blank = graded(typed(), says(1, Given::Unknown), Grade::Again);
    assert_eq!(blank.said(), None);
    assert_eq!(chosen.step(Event::Next).said(), None);
}
