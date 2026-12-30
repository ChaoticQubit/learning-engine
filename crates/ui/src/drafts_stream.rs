use contract::NewQuestion;
use js_sys::futures::JsFuture;
use js_sys::{Reflect, Uint8Array};
use web_sys::{ReadableStream, ReadableStreamDefaultReader};

use crate::error::BackendError;
use crate::questions::draft_lines::DraftLines;

/// Hands over each question of an answer as its bytes reach the browser.
pub(crate) async fn read_drafts(
    body: Option<ReadableStream>,
    most: u8,
    came: &mut dyn FnMut(NewQuestion),
) -> Result<(), BackendError> {
    let reader = body.and_then(|body| ReadableStreamDefaultReader::new(&body).ok());
    let reader = reader.ok_or(BackendError::NotThere)?;
    let mut lines = DraftLines::new(most);
    while let Some(piece) = next(&reader).await? {
        lines.read(&piece, came)?;
    }
    lines.closed()
}

async fn next(reader: &ReadableStreamDefaultReader) -> Result<Option<Vec<u8>>, BackendError> {
    let read = JsFuture::from(reader.read()).await;
    let read = read.map_err(|_| BackendError::NotThere)?;
    let part = |name: &str| {
        let found = Reflect::get(read.as_ref(), &name.into());
        found.map_err(|_| BackendError::NotThere)
    };
    if part("done")?.is_truthy() {
        return Ok(None);
    }
    Ok(Some(Uint8Array::new(&part("value")?).to_vec()))
}
