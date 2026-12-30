use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::screens::page::timer::after;

const WAIT: i32 = 100;

/// Presses the control named `id` as soon as it is there, for at most `tries`
/// tenths of a second.
pub(crate) fn press_when_there(id: &'static str, tries: u32) {
    let document = web_sys::window().and_then(|window| window.document());
    let found = document.and_then(|document| document.get_element_by_id(id));
    match found.map(JsCast::dyn_into::<HtmlElement>) {
        Some(Ok(control)) => control.click(),
        _ if tries > 0 => {
            after(WAIT, move || press_when_there(id, tries - 1));
        }
        _ => {}
    }
}
