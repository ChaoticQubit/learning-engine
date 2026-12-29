use contract::Grade;
use ui::{Action, Event, Focus, Given, Phase, Press, Session, action, focus_of};

use crate::fake::{Fake, Fault, verdict};
use crate::session::{choice, left_unsure, says, session, settled, typed};

fn press(key: &str, focus: Focus) -> Press<'_> {
    Press {
        key,
        focus,
        modified: false,
        repeat: false,
    }
}

fn on_page(state: &Session, key: &str) -> Option<Action> {
    action(state, press(key, Focus::Page))
}

#[test]
fn digits_choose_and_zero_gives_up() {
    let state = session([choice()]);
    assert_eq!(on_page(&state, "1"), Some(Action::Choose(0)));
    assert_eq!(on_page(&state, "2"), Some(Action::Choose(1)));
    let on_button = action(&state, press("2", Focus::Control));
    assert_eq!(on_button, Some(Action::Choose(1)));
    assert_eq!(on_page(&state, "0"), Some(Action::Unknown));
    for key in ["3", "12", "+1", "a", "Enter"] {
        assert_eq!(on_page(&state, key), None, "{key}");
    }
    assert_eq!(on_page(&session([typed()]), "1"), None);
}

#[test]
fn no_shortcut_fires_while_typing_held_or_with_a_modifier() {
    let state = session([choice()]);
    assert_eq!(action(&state, press("1", Focus::Field)), None);
    let mut modified = press("1", Focus::Page);
    modified.modified = true;
    let mut held = press("1", Focus::Page);
    held.repeat = true;
    assert_eq!(action(&state, modified), None);
    assert_eq!(action(&state, held), None);
}

#[test]
fn after_an_unsure_verdict_digits_judge() {
    let fake = Fake::default();
    let unsure = left_unsure(&fake);
    assert_eq!(on_page(&unsure, "1"), Some(Action::Judge(true)));
    assert_eq!(on_page(&unsure, "2"), Some(Action::Judge(false)));
    assert_eq!(on_page(&unsure, "3"), Some(Action::Skip));
    assert_eq!(on_page(&unsure, "Enter"), None);
}

#[test]
fn enter_goes_on_from_a_verdict_unless_a_control_takes_it() {
    let fake = Fake::default();
    let shown = settled(session([typed()]), says(1, Given::Unknown), &fake);
    assert_eq!(shown.phase(), &Phase::Shown(verdict(Grade::Again)));
    assert_eq!(on_page(&shown, "Enter"), Some(Action::Next));
    assert_eq!(action(&shown, press("Enter", Focus::Control)), None);
    assert_eq!(on_page(&shown, "1"), None);
    assert_eq!(on_page(&shown.step(Event::Next), "Enter"), None);
}

#[test]
fn no_key_acts_on_a_reply_that_is_under_way_or_failed() {
    let sending = session([choice()]).step(says(1, Given::Option(0)));
    let fake = Fake::failing([Fault::Down]);
    let failed = settled(session([choice()]), says(1, Given::Option(0)), &fake);
    assert!(matches!(failed.phase(), Phase::Failed(..)));
    for key in ["0", "1", "3", "Enter"] {
        assert_eq!(on_page(&sending, key), None, "{key}");
        assert_eq!(on_page(&failed, key), None, "{key}");
    }
}

#[test]
fn what_opens_and_closes_takes_enter_itself() {
    assert_eq!(focus_of("SUMMARY", None), Focus::Control);
    assert_eq!(focus_of("BUTTON", None), Focus::Control);
    assert_eq!(focus_of("INPUT", Some("checkbox")), Focus::Control);
    assert_eq!(focus_of("INPUT", None), Focus::Field);
    assert_eq!(focus_of("TEXTAREA", None), Focus::Field);
    assert_eq!(focus_of("SECTION", None), Focus::Page);
}
