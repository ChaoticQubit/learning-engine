use std::pin::pin;
use std::task::Poll;

use contract::{AnswerId, Ask, Grade, Help, QuestionId, StudyCard, StudyCards, kind};
use ui::{BackendError, Event, Given, Outcome, Phase, Session, new_id, send};
use uuid::Uuid;

use crate::fake::{Fake, Fault, poll_once, refused, run, verdict};

fn question(number: u128) -> QuestionId {
    QuestionId::from_uuid(Uuid::from_u128(number))
}

pub(crate) fn id(number: u128) -> AnswerId {
    AnswerId::from_uuid(Uuid::from_u128(number))
}

pub(crate) fn typed() -> Ask {
    Ask::Typed {
        prompt: "Capital of France?".to_owned(),
    }
}

pub(crate) fn choice() -> Ask {
    Ask::Choice {
        prompt: "Capital of France?".to_owned(),
        options: vec!["Lyon".to_owned(), "Paris".to_owned()],
    }
}

pub(crate) fn session(asks: impl IntoIterator<Item = Ask>) -> Session {
    let card = |(number, ask)| StudyCard {
        question: question(number),
        book: None,
        ask,
    };
    Session::new(StudyCards {
        cards: (1..).zip(asks).map(card).collect(),
        left_out: 2,
    })
}

pub(crate) fn says(number: u128, given: Given) -> Event {
    Event::Reply {
        id: id(number),
        given,
        help: Help::None,
        taken_ms: 1200,
    }
}

pub(crate) fn text(number: u128, words: &str) -> Event {
    says(number, Given::Text(words.to_owned()))
}

pub(crate) fn judges(number: u128, knew: bool) -> Event {
    Event::Judge {
        id: id(number),
        knew,
        taken_ms: 500,
    }
}

/// `event`, then whatever the program makes of what it set off.
pub(crate) fn settled(session: Session, event: Event, fake: &Fake) -> Session {
    let mut session = session.step(event);
    while let Some(outgoing) = session.outgoing().cloned() {
        session = session.step(run(send(fake, &outgoing)));
    }
    session
}

/// A typed card after a reply that the app cannot tell, and no AI: the learner
/// compares it themself.
pub(crate) fn left_unsure(fake: &Fake) -> Session {
    settled(session([typed()]), text(1, "Lyon"), fake).step(Event::Amend)
}

fn unchanged(session: &Session, events: impl IntoIterator<Item = Event>) {
    for event in events {
        assert_eq!(&session.clone().step(event.clone()), session, "{event:?}");
    }
}

#[test]
fn a_right_reply_is_shown_and_counted() {
    let fake = Fake::default();
    let shown = settled(session([typed()]), text(1, "Paris"), &fake);
    assert_eq!(shown.phase(), &Phase::Shown(verdict(Grade::Good)));
    assert_eq!(shown.card().map(|card| card.question), Some(question(1)));
    let done = shown.step(Event::Next);
    assert_eq!(done.phase(), &Phase::Done);
    assert_eq!(done.card(), None);
    let outcome = Outcome {
        question: question(1),
        grade: Some(Grade::Good),
        partly: false,
        guessed: false,
        due: None,
    };
    assert_eq!(done.outcomes(), [outcome]);
    assert_eq!((done.total(), done.left_out()), (1, 2));
}

#[test]
fn a_session_without_cards_is_over() {
    assert_eq!(session([]).phase(), &Phase::Done);
}

#[test]
fn a_choice_goes_as_its_index_and_not_knowing_as_blank() {
    let chosen = session([choice()]).step(says(1, Given::Option(1)));
    let unknown = session([typed()]).step(says(2, Given::Unknown));
    for (state, expected) in [(chosen, "1"), (unknown, "")] {
        let fake = Fake::default();
        run(send(&fake, state.outgoing().expect("on its way")));
        let saved: Vec<String> = fake.saved.borrow().values().cloned().collect();
        assert_eq!(saved, [expected]);
    }
}

#[test]
fn a_reply_that_does_not_fit_the_card_changes_nothing() {
    let choosing = session([choice()]);
    unchanged(&choosing, [says(1, Given::Option(2)), text(1, "Paris")]);
    let typing = session([typed()]);
    unchanged(&typing, [says(1, Given::Option(0)), text(1, "  ")]);
    unchanged(&typing, [judges(1, true), Event::Next, Event::Skip]);
    unchanged(&typing, [Event::Retry, Event::Amend]);
}

#[test]
fn nothing_happens_twice_while_a_reply_is_on_its_way() {
    let fake = Fake::default();
    fake.held.set(true);
    let sending = session([typed()]).step(text(1, "Paris"));
    let outgoing = sending.outgoing().expect("on its way").clone();
    let mut call = pin!(send(&fake, &outgoing));
    assert!(poll_once(call.as_mut()).is_pending());
    unchanged(&sending, [text(2, "Lyon"), judges(4, true), Event::Retry]);
    unchanged(&sending, [Event::Amend, Event::Skip, Event::Next]);
    fake.held.set(false);
    let Poll::Ready(answered) = poll_once(call.as_mut()) else {
        panic!("released, and still not back");
    };
    let shown = sending.step(answered.clone());
    assert_eq!(shown.phase(), &Phase::Shown(verdict(Grade::Good)));
    unchanged(&shown, [answered]);
}

#[test]
fn an_answer_to_something_else_changes_nothing() {
    let sending = session([typed()]).step(text(2, "Paris"));
    let late = |result| Event::Answered { id: id(1), result };
    let failure = late(Err(BackendError::NotThere));
    unchanged(&sending, [late(Ok(verdict(Grade::Again))), failure]);
}

#[test]
fn an_answer_that_got_no_reply_is_sent_again_and_counts_once() {
    for (fault, kept_at_first) in [(Fault::Lost, 1), (Fault::Down, 0)] {
        let fake = Fake::failing([fault]);
        let failed = settled(session([typed()]), text(1, "Paris"), &fake);
        assert!(matches!(
            failed.phase(),
            Phase::Failed(_, BackendError::NotThere)
        ));
        assert_eq!(fake.saved.borrow().len(), kept_at_first);
        unchanged(&failed, [text(2, "Lyon"), Event::Amend, Event::Next]);
        let shown = settled(failed, Event::Retry, &fake);
        assert_eq!(shown.phase(), &Phase::Shown(verdict(Grade::Good)));
        assert_eq!(*fake.sent.borrow(), [id(1), id(1)]);
        assert_eq!(fake.saved.borrow().len(), 1);
        assert_eq!(shown.step(Event::Next).count(Some(Grade::Good)), 1);
    }
}

#[test]
fn a_refused_reply_can_be_given_anew_or_left() {
    let fake = Fake::failing([Fault::Refuses]);
    let failed = settled(session([typed(), typed()]), text(1, "Paris"), &fake);
    assert!(matches!(failed.phase(), Phase::Failed(_, why) if *why == refused()));
    assert_eq!(failed.clone().step(Event::Amend).phase(), &Phase::Asking);
    let left = failed.step(Event::Skip);
    assert_eq!(left.phase(), &Phase::Asking);
    assert_eq!(left.card().map(|card| card.question), Some(question(2)));
    assert_eq!(left.count(None), 1);
}

#[test]
fn an_unsure_reply_waits_for_the_learner() {
    let fake = Fake::default();
    let unsure = left_unsure(&fake);
    assert_eq!(unsure.phase(), &Phase::Unsure(verdict(Grade::Unsure)));
    unchanged(&unsure, [text(2, "Paris"), Event::Next, Event::Retry]);
    let shown = settled(unsure, judges(2, true), &fake);
    assert_eq!(shown.phase(), &Phase::Shown(verdict(Grade::Good)));
    assert_eq!(shown.step(Event::Next).count(Some(Grade::Good)), 1);
}

#[test]
fn a_lost_judgement_keeps_its_own_id() {
    let fake = Fake::default();
    let unsure = left_unsure(&fake);
    fake.faults.borrow_mut().push_back(Fault::Lost);
    let failed = settled(unsure, judges(2, false), &fake);
    unchanged(&failed, [judges(3, true)]);
    let shown = settled(failed, Event::Retry, &fake);
    assert_eq!(shown.phase(), &Phase::Shown(verdict(Grade::Again)));
    assert_eq!(*fake.sent.borrow(), [id(1), id(2), id(2)]);
    assert_eq!(fake.saved.borrow().len(), 2);
}

#[test]
fn a_refused_judgement_can_be_made_again() {
    let fake = Fake::default();
    let unsure = left_unsure(&fake);
    fake.faults.borrow_mut().push_back(Fault::Refuses);
    let failed = settled(unsure.clone(), judges(2, true), &fake);
    assert_eq!(failed.step(Event::Amend), unsure);
}

#[test]
fn an_unsure_card_can_be_left_uncounted() {
    let fake = Fake::default();
    let unsure = left_unsure(&fake);
    let done = unsure.step(Event::Skip);
    assert_eq!(done.phase(), &Phase::Done);
    assert_eq!((done.count(None), done.count(Some(Grade::Unsure))), (1, 0));
}

#[test]
fn new_ids_differ() {
    assert_ne!(new_id::<kind::Answer>(), new_id());
}
