use std::collections::BTreeSet;

use contract::{BookId, CaptureId, HighlightId, Scope};
use gateway_store::{ContentHash, StoreError};

use super::marks::HeldMark;
use super::store::{State, find, owned};

pub(super) fn video(state: &mut State, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
    let hash = find(&state.videos, scope, &video)
        .ok_or(StoreError::NotFound)?
        .hash;
    drop_waiting(state, |held| held.waits_from(video));
    for (_, held) in state.marks.values_mut() {
        held.forget(video);
    }
    state.video_pages.retain(|(of, _), _| *of != video);
    state.videos.remove(&video);
    unused_file(state, scope, hash);
    Ok(())
}

pub(super) fn book(state: &mut State, scope: &Scope, id: BookId) -> Result<(), StoreError> {
    let hash = find(&state.books, scope, &id)
        .ok_or(StoreError::NotFound)?
        .hash();
    let videos: Vec<(CaptureId, ContentHash)> = owned(&state.videos, scope)
        .filter(|video| video.book == id)
        .map(|video| (video.id, video.hash))
        .collect();
    state
        .questions
        .retain(|_, (owner, question)| !(owner == scope && question.book == Some(id)));
    let asked = &state.questions;
    state
        .answers
        .retain(|_, (_, answer)| asked.contains_key(&answer.question));
    state
        .memories
        .retain(|question, _| asked.contains_key(question));
    state.marks.retain(|_, (_, held)| !held.is_of(id));
    state.books.remove(&id);
    for &(of, _) in &videos {
        state.video_pages.retain(|(video, _), _| *video != of);
        state.videos.remove(&of);
    }
    for hash in videos.into_iter().map(|(_, hash)| hash).chain([hash]) {
        unused_file(state, scope, hash);
    }
    Ok(())
}

/// Drops the waiting marks that `replaced` picks, but none that a question
/// names.
pub(super) fn drop_waiting(state: &mut State, replaced: impl Fn(&HeldMark) -> bool) {
    let questions = state.questions.values();
    let named: BTreeSet<HighlightId> = questions.filter_map(|(_, one)| one.mark).collect();
    state
        .marks
        .retain(|id, (_, held)| named.contains(id) || !replaced(held));
}

/// Removes the file unless a book or a video of the learner still names it.
fn unused_file(state: &mut State, scope: &Scope, hash: ContentHash) {
    let of_book = owned(&state.books, scope).any(|shelved| shelved.hash() == hash);
    let of_video = owned(&state.videos, scope).any(|video| video.hash == hash);
    if !of_book && !of_video {
        state.files.remove(&(*scope, hash));
    }
}
