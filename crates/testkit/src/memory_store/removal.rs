use contract::{CaptureId, Scope};
use gateway_store::{ContentHash, StoreError};

use super::store::{State, find, owned};

pub(super) fn video(state: &mut State, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
    let hash = find(&state.videos, scope, &video)
        .ok_or(StoreError::NotFound)?
        .hash;
    state.marks.retain(|_, (_, held)| !held.waits_from(video));
    for (_, held) in state.marks.values_mut() {
        held.forget(video);
    }
    state.video_pages.retain(|(of, _), _| *of != video);
    state.videos.remove(&video);
    unused_file(state, scope, hash);
    Ok(())
}

/// Removes the file unless a book or a video of the learner still names it.
fn unused_file(state: &mut State, scope: &Scope, hash: ContentHash) {
    let of_book = owned(&state.books, scope).any(|shelved| shelved.hash() == hash);
    let of_video = owned(&state.videos, scope).any(|video| video.hash == hash);
    if !of_book && !of_video {
        state.files.remove(&(*scope, hash));
    }
}
