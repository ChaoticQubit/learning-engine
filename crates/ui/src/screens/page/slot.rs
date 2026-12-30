use std::rc::Rc;

use dioxus::prelude::*;

use crate::error::BackendError;
use crate::screens::load::Failed;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::reader::Reader;
use crate::screens::page::sheet::Sheet;

/// The room of one page, as large before it is loaded as after.
#[component]
pub(crate) fn Slot(
    page: u32,
    shape: String,
    label: String,
    held: Option<Result<Rc<Loaded>, BackendError>>,
) -> Element {
    let reader = use_context::<Reader>();
    let here = (reader.at)() == page;
    rsx! {
        div {
            id: "leaf-{page}",
            class: if here { "leaf here" } else { "leaf" },
            aspect_ratio: "{shape}",
            match held {
                Some(Ok(loaded)) => rsx! { Sheet { page, loaded, label } },
                Some(Err(why)) => rsx! { Failed { why, retry: move |()| again(reader) } },
                None => rsx! { p { class: "blank", "Loading {label}…" } },
            }
        }
    }
}

/// Asks anew for every page that failed, as whatever stopped one has mostly
/// stopped the others too.
fn again(mut reader: Reader) {
    reader.held.write().retain(|_, loaded| loaded.is_ok());
    reader.wanted.write();
}
