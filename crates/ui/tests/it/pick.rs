use ui::{Event, Given, Phase, Session};

use crate::fake::{Fake, Fault};
use crate::session::{choice, says, session, settled, typed};

fn picks(state: Session, index: usize) -> Session {
    state.step(Event::Pick(index))
}

#[test]
fn a_pick_sends_nothing_and_another_replaces_it() {
    let state = picks(session([choice()]), 0);
    assert_eq!(state.picked(), Some(0));
    let changed = picks(state, 1);
    assert_eq!(changed.picked(), Some(1));
    assert_eq!(changed.phase(), &Phase::Asking);
    assert_eq!(changed.outgoing(), None);
}

#[test]
fn only_an_option_of_the_question_being_asked_is_picked() {
    assert_eq!(picks(session([choice()]), 2).picked(), None);
    assert_eq!(picks(session([typed()]), 0).picked(), None);
    let sending = session([choice()]).step(says(1, Given::Option(0)));
    assert_eq!(picks(sending, 1).picked(), None);
}

#[test]
fn the_next_question_starts_with_nothing_picked() {
    let state = picks(session([choice(), choice()]), 1);
    let shown = settled(state, says(1, Given::Option(1)), &Fake::default());
    assert_eq!(shown.step(Event::Next).picked(), None);
}

#[test]
fn a_failed_send_keeps_the_pick_when_tried_again_or_taken_back() {
    let fake = Fake::failing([Fault::Refuses, Fault::Refuses]);
    let state = picks(session([choice()]), 1);
    let failed = settled(state, says(1, Given::Option(1)), &fake);
    let again = settled(failed, Event::Retry, &fake);
    assert_eq!(again.picked(), Some(1));
    let amended = again.step(Event::Amend);
    assert_eq!(amended.phase(), &Phase::Asking);
    assert_eq!(amended.picked(), Some(1));
}
