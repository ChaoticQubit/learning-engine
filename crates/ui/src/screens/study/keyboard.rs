use dioxus::prelude::*;

use crate::keys::{Action, Focus, Press, action, focus_of};
use crate::session::Session;

/// What the key of `event` asks of `session`.
pub(crate) fn asked_by(session: &Session, event: &KeyboardEvent) -> Option<Action> {
    let held = Modifiers::CONTROL | Modifiers::ALT | Modifiers::META;
    let key = event.key().to_string();
    let press = Press {
        key: &key,
        focus: focus(),
        modified: event.modifiers().intersects(held),
        repeat: event.is_auto_repeating(),
    };
    action(session, press)
}

/// Where the focus is now.
fn focus() -> Focus {
    let document = web_sys::window().and_then(|window| window.document());
    let Some(element) = document.and_then(|document| document.active_element()) else {
        return Focus::Page;
    };
    let kind = element.get_attribute("type");
    focus_of(&element.tag_name(), kind.as_deref())
}
