use async_trait::async_trait;
use contract::{BookId, CaptureId, HighlightId, Mark, MarkState, Scope, VideoPage};
use gateway_store::{FilmedPage, MarkStore, NewJob, StoreError, Video, in_page_order, unsaved};

use super::MemoryStore;
use super::jobs::add_jobs;
use super::removal;
use super::store::{State, find, known, owned};

/// A mark and the page of its video that gave it.
#[derive(Clone, Debug)]
pub(super) struct HeldMark {
    number: Option<u32>,
    mark: Mark,
}

impl HeldMark {
    pub(super) fn is_of(&self, book: BookId) -> bool {
        self.mark.book == book
    }

    pub(super) fn waits_from(&self, video: CaptureId) -> bool {
        self.mark.video == Some(video) && self.mark.state == MarkState::Waiting
    }

    /// Unnames `video`, which is removed.
    pub(super) fn forget(&mut self, video: CaptureId) {
        if self.mark.video == Some(video) {
            self.mark.video = None;
            self.number = None;
        }
    }
}

#[async_trait]
impl MarkStore for MemoryStore {
    async fn add_video(
        &self,
        scope: &Scope,
        video: &Video,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(|state| add_video(state, scope, video, announce))
    }

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.step(|state| Ok(find(&state.videos, scope, &id).copied()))
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.step(|state| {
            find(&state.books, scope, &book).ok_or(StoreError::NotFound)?;
            let mut videos: Vec<Video> = owned(&state.videos, scope)
                .filter(|video| video.book == book)
                .copied()
                .collect();
            videos.sort_by_key(|video| (video.added, video.id));
            Ok(videos)
        })
    }

    async fn keep_page(
        &self,
        scope: &Scope,
        video: CaptureId,
        page: &FilmedPage,
    ) -> Result<(), StoreError> {
        self.step(|state| keep_page(state, scope, video, page))
    }

    async fn video_pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, StoreError> {
        self.step(|state| {
            find(&state.videos, scope, &video).ok_or(StoreError::NotFound)?;
            let pages = state.video_pages.range((video, 0)..=(video, u32::MAX));
            Ok(pages.map(|(_, page)| *page).collect())
        })
    }

    async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, StoreError> {
        self.step(|state| {
            find(&state.books, scope, &book).ok_or(StoreError::NotFound)?;
            let mut marks = marks_of(state, scope, book);
            in_page_order(&mut marks);
            Ok(marks)
        })
    }

    async fn set_mark_state(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), StoreError> {
        self.step(|data| {
            let held = data.marks.get_mut(&mark);
            let (_, held) = held
                .filter(|(owner, _)| owner == scope)
                .ok_or(StoreError::NotFound)?;
            held.mark.state = state;
            Ok(())
        })
    }

    async fn remove_video(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
        self.step(|state| removal::video(state, scope, video))
    }
}

fn add_video(
    state: &mut State,
    scope: &Scope,
    video: &Video,
    announce: &[NewJob],
) -> Result<(), StoreError> {
    find(&state.books, scope, &video.book).ok_or(StoreError::NotFound)?;
    if known(&state.videos, scope, &video.id, |old| old == video)? {
        return Ok(());
    }
    let same_file = |old: &Video| old.book == video.book && old.hash == video.hash;
    if owned(&state.videos, scope).any(same_file) {
        return Err(StoreError::Duplicate);
    }
    state.videos.insert(video.id, (*scope, *video));
    add_jobs(state, scope, announce).map(drop)
}

fn marks_of(state: &State, scope: &Scope, book: BookId) -> Vec<Mark> {
    owned(&state.marks, scope)
        .filter(|held| held.mark.book == book)
        .map(|held| held.mark.clone())
        .collect()
}

fn keep_page(
    state: &mut State,
    scope: &Scope,
    video: CaptureId,
    filmed: &FilmedPage,
) -> Result<(), StoreError> {
    let book = find(&state.videos, scope, &video)
        .ok_or(StoreError::NotFound)?
        .book;
    let number = filmed.number();
    state
        .marks
        .retain(|_, (_, held)| !(held.waits_from(video) && held.number == Some(number)));
    let kept = VideoPage {
        number,
        page: filmed.page(),
        state: filmed.state(),
    };
    state.video_pages.insert((video, number), kept);
    let Some(page) = filmed.page() else {
        return Ok(());
    };
    let mut saved = marks_of(state, scope, book);
    saved.retain(|mark| mark.page == page);
    for found in unsaved(page, filmed.marks(), &saved) {
        let mark = Mark {
            video: Some(video),
            book,
            page,
            state: MarkState::Waiting,
            found: found.clone(),
        };
        let held = HeldMark {
            number: Some(number),
            mark,
        };
        if state.marks.insert(found.id, (*scope, held)).is_some() {
            return Err(StoreError::Duplicate);
        }
    }
    Ok(())
}
