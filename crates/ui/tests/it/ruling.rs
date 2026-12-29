use contract::{Ask, Grade, Ruling};
use ui::{BackendError, Event, Outgoing, Phase, Session, send};

use crate::fake::{Fake, refused, ruled, run, verdict};
use crate::session::{choice, id, session, settled, text, typed};

/// A typed card whose unclear reply is on its way to the AI.
fn being_read(fake: &Fake) -> Session {
    let sent = session([typed()]).step(text(1, "Lyon"));
    let outgoing = sent.outgoing().expect("on its way").clone();
    sent.step(run(send(fake, &outgoing)))
}

fn read_as(ruling: Ruling) -> Session {
    let fake = Fake::ruling([Ok(ruling)]);
    settled(session([typed()]), text(1, "Lyon"), &fake)
}

fn concedes(number: u128) -> Event {
    Event::Concede {
        id: id(number),
        taken_ms: 300,
    }
}

fn overrules(number: u128) -> Event {
    Event::Overrule {
        id: id(number),
        taken_ms: 300,
    }
}

#[test]
fn an_unclear_typed_reply_goes_to_the_ai_once_it_is_saved() {
    let reading = being_read(&Fake::default());
    assert!(matches!(
        reading.outgoing(),
        Some(Outgoing::Ruling { answer, .. }) if *answer == id(1)
    ));
    assert_eq!(reading.said(), Some("Lyon"));
}

#[test]
fn what_the_app_can_tell_and_other_kinds_never_wait_for_the_ai() {
    let gap = Ask::Cloze {
        before: "The ".to_owned(),
        after: ".".to_owned(),
    };
    for (ask, words) in [(typed(), "Paris"), (typed(), "Nice"), (gap, "Lyon")] {
        let fake = Fake::default();
        let after = settled(session([ask]), text(1, words), &fake);
        assert!(!matches!(after.phase(), Phase::Sending(_)), "{after:?}");
        assert!(fake.asked.borrow().is_empty(), "{words}");
    }
    assert!(session([choice()]).outgoing().is_none());
}

#[test]
fn the_ruling_is_shown_and_counted() {
    for (ruling, grade, partly) in [
        (Ruling::Right, Grade::Good, false),
        (Ruling::Partly, Grade::Again, true),
        (Ruling::Wrong, Grade::Again, false),
    ] {
        let shown = read_as(ruling);
        assert_eq!(shown.phase(), &Phase::Shown(ruled(ruling)));
        let done = shown.step(Event::Next);
        let end = done.outcomes()[0];
        assert_eq!((end.grade, end.partly), (Some(grade), partly));
    }
}

#[test]
fn the_learner_has_the_last_word_on_a_ruling() {
    for (ruling, can_overrule, can_concede) in [
        (Ruling::Right, false, true),
        (Ruling::Partly, true, true),
        (Ruling::Wrong, true, false),
    ] {
        let shown = read_as(ruling);
        let may = (shown.can_overrule(), shown.can_concede());
        assert_eq!(may, (can_overrule, can_concede), "{ruling:?}");
    }
    for (ruling, event, grade) in [
        (Ruling::Right, concedes(2), Grade::Again),
        (Ruling::Wrong, overrules(2), Grade::Good),
    ] {
        let fake = Fake::default();
        let said = settled(read_as(ruling), event, &fake);
        assert_eq!(said.phase(), &Phase::Shown(verdict(grade)));
        assert_eq!(*fake.judged.borrow(), [id(1)]);
        assert!(!said.can_overrule() && !said.can_concede());
    }
}

#[test]
fn a_ruling_that_fails_offers_another_try_and_comparing() {
    for why in [BackendError::NotThere, refused()] {
        let fake = Fake::ruling([Err(why), Ok(Ruling::Right)]);
        let failed = settled(session([typed()]), text(1, "Lyon"), &fake);
        assert!(matches!(failed.phase(), Phase::Failed(..)));
        assert!(failed.can_amend());
        let compared = failed.clone().step(Event::Amend);
        assert_eq!(compared.phase(), &Phase::Unsure(verdict(Grade::Unsure)));
        let shown = settled(failed, Event::Retry, &fake);
        assert_eq!(shown.phase(), &Phase::Shown(ruled(Ruling::Right)));
        assert_eq!(*fake.asked.borrow(), [id(1), id(1)]);
    }
}
