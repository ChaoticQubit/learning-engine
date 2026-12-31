use contract::{KEY_HEADER, KEY_SCHEME};
use js_sys::Promise;
use js_sys::futures::JsFuture;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{File, ProgressEvent, XmlHttpRequest};

use crate::error::BackendError;
use crate::kept_key;
use crate::response::check;

/// A request that will take the bytes of a video. The browser reads them from
/// the file as they go, so the page never holds the whole of it.
pub(crate) fn request(path: &str, kind: &str) -> Result<XmlHttpRequest, BackendError> {
    let request = XmlHttpRequest::new().map_err(|_| BackendError::NotThere)?;
    let opened = request.open("POST", path);
    opened.map_err(|_| BackendError::NotThere)?;
    let typed = request.set_request_header("content-type", kind);
    typed.map_err(|_| BackendError::NotThere)?;
    if let Some(key) = kept_key::kept() {
        let said = format!("{KEY_SCHEME}{key}");
        let set = request.set_request_header(KEY_HEADER, &said);
        set.map_err(|_| BackendError::NotThere)?;
    }
    Ok(request)
}

/// Sends the file and tells how many of its bytes have left. Aborting the
/// request ends it as a broken connection does.
pub(crate) async fn send(
    request: &XmlHttpRequest,
    file: &File,
    mut sent: impl FnMut(u64) + 'static,
) -> Result<(), BackendError> {
    let told = Closure::<dyn FnMut(ProgressEvent)>::new(move |event: ProgressEvent| {
        sent(event.loaded() as u64);
    });
    let upload = request.upload().map_err(|_| BackendError::NotThere)?;
    upload.set_onprogress(Some(told.as_ref().unchecked_ref()));
    let mut started = Ok(());
    let ended = Promise::new(&mut |done, _| {
        request.set_onloadend(Some(&done));
        started = request.send_with_opt_blob(Some(file));
    });
    started.map_err(|_| BackendError::NotThere)?;
    drop(JsFuture::from(ended).await);
    upload.set_onprogress(None);
    let status = request.status().map_err(|_| BackendError::NotThere)?;
    if status == 0 {
        return Err(BackendError::NotThere);
    }
    let body = request.response_text().ok().flatten().unwrap_or_default();
    check(status, body.as_bytes())
}
