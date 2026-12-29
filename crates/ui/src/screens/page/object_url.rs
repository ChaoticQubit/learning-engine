use dioxus::prelude::*;
use web_sys::{Blob, BlobPropertyBag, Url};

/// An address for the picture in `png`, given back when the component goes.
pub(crate) fn use_object_url(png: &[u8]) -> Option<String> {
    let url = use_hook(|| make(png));
    let held = url.clone();
    use_drop(move || {
        if let Some(url) = held {
            drop(Url::revoke_object_url(&url));
        }
    });
    url
}

fn make(png: &[u8]) -> Option<String> {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(png));
    let kind = BlobPropertyBag::new();
    kind.set_type("image/png");
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &kind).ok()?;
    Url::create_object_url_with_blob(&blob).ok()
}
