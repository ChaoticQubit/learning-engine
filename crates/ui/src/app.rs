use std::rc::Rc;

use dioxus::prelude::*;

use crate::backend::Backend;
use crate::http::HttpBackend;

/// Puts the screens into the page, speaking to the program that served them.
pub fn start() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let backend = use_hook(|| Rc::new(HttpBackend) as Rc<dyn Backend>);
    let listing = Rc::clone(&backend);
    let mut books = use_resource(move || {
        let backend = Rc::clone(&listing);
        async move { backend.books().await }
    });
    let add = move |event: FormEvent| {
        let backend = Rc::clone(&backend);
        async move {
            let Some(file) = event.files().into_iter().next() else {
                return;
            };
            if let Ok(bytes) = file.read_bytes().await {
                let added = backend.add_book(&file.name(), bytes.to_vec()).await;
                drop(added);
                books.restart();
            }
        }
    };
    let list = match &*books.read() {
        None => rsx! { p { "Waiting" } },
        Some(Err(why)) => rsx! { p { "{why}" } },
        Some(Ok(cards)) => rsx! {
            ul { for card in cards { li { key: "{card.id.uuid()}", "{card.title}" } } }
        },
    };
    rsx! {
        h1 { "Books" }
        input { r#type: "file", accept: "application/pdf", onchange: add }
        {list}
        p { "data-testid": "new-id", "{crate::new_id::new_id::<()>().uuid()}" }
    }
}
