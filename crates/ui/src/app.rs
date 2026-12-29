use std::rc::Rc;

use dioxus::prelude::*;

use crate::address::use_place;
use crate::backend::Backend;
use crate::books::Books;
use crate::http::HttpBackend;
use crate::place::Place;
use crate::shell::Shell;
use crate::today::Today;

/// Puts the screens into the page, speaking to the program that served them.
pub fn start() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Rc::new(HttpBackend) as Rc<dyn Backend>);
    let place = use_place();
    rsx! {
        Shell { place: place(),
            match place() {
                Place::Today => rsx! { Today {} },
                Place::Books => rsx! { Books {} },
            }
        }
    }
}
