use contract::Ask;

use crate::phase::Phase;
use crate::session::Session;

/// Where the focus is when a key is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// The learner is typing.
    Field,
    /// A button or link, which takes `Enter` itself.
    Control,
    Page,
}

/// Where an element puts the focus. `kind` is the type of an input.
pub fn focus_of(tag: &str, kind: Option<&str>) -> Focus {
    match tag {
        "TEXTAREA" => Focus::Field,
        "INPUT" if kind != Some("checkbox") => Focus::Field,
        "BUTTON" | "A" | "INPUT" | "SUMMARY" => Focus::Control,
        _ => Focus::Page,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Press<'a> {
    /// The name the browser gives the key.
    pub key: &'a str,
    pub focus: Focus,
    /// Control, Alt or the command key is down.
    pub modified: bool,
    /// The key is being held down.
    pub repeat: bool,
}

/// What a key asks for in a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Choose(usize),
    Unknown,
    Judge(bool),
    Skip,
    Next,
}

/// What `press` means now; `None` while typing, or if it means nothing.
pub fn action(session: &Session, press: Press<'_>) -> Option<Action> {
    if press.modified || press.repeat || press.focus == Focus::Field {
        return None;
    }
    match session.phase() {
        Phase::Asking => while_asking(&session.card()?.ask, press.key),
        Phase::Unsure(_) => match press.key {
            "1" => Some(Action::Judge(true)),
            "2" => Some(Action::Judge(false)),
            "3" => Some(Action::Skip),
            _ => None,
        },
        Phase::Shown(_) => {
            let goes_on = press.key == "Enter" && press.focus == Focus::Page;
            goes_on.then_some(Action::Next)
        }
        Phase::Sending(_) | Phase::Failed(..) | Phase::Done => None,
    }
}

fn while_asking(ask: &Ask, key: &str) -> Option<Action> {
    if key == "0" {
        return Some(Action::Unknown);
    }
    let Ask::Choice { options, .. } = ask else {
        return None;
    };
    let &[digit @ b'1'..=b'9'] = key.as_bytes() else {
        return None;
    };
    let index = usize::from(digit - b'1');
    (index < options.len()).then_some(Action::Choose(index))
}
