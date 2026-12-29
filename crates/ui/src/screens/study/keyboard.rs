use dioxus::prelude::*;

use crate::keys::{Action, Focus, Press, action};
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
    match element.tag_name().as_str() {
        "TEXTAREA" => Focus::Field,
        "INPUT" if element.get_attribute("type").as_deref() != Some("checkbox") => Focus::Field,
        "BUTTON" | "A" | "INPUT" => Focus::Control,
        _ => Focus::Page,
    }
}
