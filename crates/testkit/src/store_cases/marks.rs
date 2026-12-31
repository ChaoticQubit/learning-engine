use std::sync::Arc;

use contract::{
    CaptureId, HighlightId, Mark, MarkKind, MarkState, NewMark, PageIndex, PageState, Sureness,
    VideoPage,
};
use gateway_store::{FilmedPage, PageReading, Store, StoreError, Video};

use super::case::{Case, Outcome, Why, cases, equal, mine, other, refused};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        every_page_of_a_video_is_kept_with_what_became_of_it,
        marks_are_listed_by_page_and_place_as_they_were_found,
        a_page_kept_twice_gives_the_same_marks,
        a_page_kept_again_replaces_only_its_waiting_marks,
        a_mark_mostly_like_a_saved_one_is_not_added,
        a_mark_id_in_use_elsewhere_changes_nothing,
        another_learners_marks_are_unknown,
    ]
}

/// Gives my learner the book of 1 and a video of `number`.
pub(super) async fn filmed(store: &dyn Store, number: u64) -> Result<Video, StoreError> {
    let book = samples::book(1);
    store.add_book(&mine(), &book, &[], &[]).await?;
    let video = samples::video(number, book.id);
    store.add_video(&mine(), &video, &[]).await?;
    Ok(video)
}

pub(super) fn mark(number: u128, ranges: &[(u32, u32)]) -> Result<NewMark, Why> {
    samples::mark(number, ranges).ok_or_else(|| Why("no such mark".to_owned()))
}

fn reading(page: u32, marks: &[NewMark], few_frames: bool) -> PageReading {
    PageReading::Read {
        page: PageIndex::new(page),
        marks: marks.to_vec(),
        few_frames,
    }
}

pub(super) async fn keep(
    store: &dyn Store,
    video: CaptureId,
    number: u32,
    page: u32,
    marks: &[NewMark],
) -> Outcome {
    let filmed = FilmedPage::new(number, reading(page, marks, false))?;
    store.keep_page(&mine(), video, &filmed).await?;
    Ok(())
}

async fn listed(store: &dyn Store) -> Result<Vec<Mark>, StoreError> {
    store.marks(&mine(), samples::book(1).id).await
}

async fn ids(store: &dyn Store) -> Result<Vec<u128>, StoreError> {
    let marks = listed(store).await?;
    Ok(marks
        .iter()
        .map(|mark| mark.found.id.uuid().as_u128())
        .collect())
}

fn waiting(video: &Video, page: u32, found: &NewMark) -> Mark {
    Mark {
        video: Some(video.id),
        book: video.book,
        page: PageIndex::new(page),
        state: MarkState::Waiting,
        questions: 0,
        found: found.clone(),
    }
}

async fn every_page_of_a_video_is_kept_with_what_became_of_it(store: Arc<dyn Store>) -> Outcome {
    let video = filmed(&*store, 1).await?;
    let one = [mark(1, &[(0, 4)])?];
    let readings = [
        (reading(7, &one, false), Some(7), PageState::MarksFound),
        (reading(8, &[], false), Some(8), PageState::NoMarks),
        (reading(9, &[], true), Some(9), PageState::TooFewFrames),
        (PageReading::NotReadable, None, PageState::NotReadable),
        (PageReading::SeveralPages, None, PageState::SeveralPages),
    ];
    let mut want = Vec::new();
    for (number, (read, page, state)) in [0_u32, 1, 2, 3, 4].into_iter().zip(readings).rev() {
        let filmed = FilmedPage::new(number, read)?;
        store.keep_page(&mine(), video.id, &filmed).await?;
        let page = page.map(PageIndex::new);
        want.insert(
            0,
            VideoPage {
                number,
                page,
                state,
            },
        );
    }
    equal(
        store.video_pages(&mine(), video.id).await?,
        want,
        "the pages",
    )
}

async fn marks_are_listed_by_page_and_place_as_they_were_found(store: Arc<dyn Store>) -> Outcome {
    let video = filmed(&*store, 1).await?;
    let later = NewMark {
        kind: MarkKind::MarginLine,
        sure: Sureness::try_from(0.21)?,
        ..mark(1, &[(30, 40), (50, 60)])?
    };
    let sooner = mark(2, &[(0, 9)])?;
    let before = mark(3, &[(90, 99)])?;
    keep(&*store, video.id, 0, 5, &[later.clone(), sooner.clone()]).await?;
    keep(&*store, video.id, 1, 2, std::slice::from_ref(&before)).await?;
    let want = vec![
        waiting(&video, 2, &before),
        waiting(&video, 5, &sooner),
        waiting(&video, 5, &later),
    ];
    equal(listed(&*store).await?, want, "the marks")
}

async fn a_page_kept_twice_gives_the_same_marks(store: Arc<dyn Store>) -> Outcome {
    let video = filmed(&*store, 1).await?;
    let marks = [mark(1, &[(0, 9)])?, mark(2, &[(20, 29)])?];
    keep(&*store, video.id, 0, 3, &marks).await?;
    let first = listed(&*store).await?;
    keep(&*store, video.id, 0, 3, &marks).await?;
    equal(listed(&*store).await?, first, "after the second time")?;
    keep(&*store, video.id, 0, 4, &marks[..1]).await?;
    let moved = vec![waiting(&video, 4, &marks[0])];
    equal(listed(&*store).await?, moved, "read as another page")
}

pub(super) fn three_marks() -> Result<[NewMark; 3], Why> {
    Ok([
        mark(1, &[(0, 9)])?,
        mark(2, &[(20, 29)])?,
        mark(3, &[(40, 49)])?,
    ])
}

/// Keeps one mark and removes another.
pub(super) async fn decide(store: &dyn Store, kept: HighlightId, removed: HighlightId) -> Outcome {
    store.set_mark_state(&mine(), kept, MarkState::Kept).await?;
    store
        .set_mark_state(&mine(), removed, MarkState::Removed)
        .await?;
    Ok(())
}

async fn a_page_kept_again_replaces_only_its_waiting_marks(store: Arc<dyn Store>) -> Outcome {
    let video = filmed(&*store, 1).await?;
    let marks = three_marks()?;
    keep(&*store, video.id, 0, 3, &marks).await?;
    keep(&*store, video.id, 1, 3, &[mark(4, &[(60, 69)])?]).await?;
    decide(&*store, marks[0].id, marks[1].id).await?;
    let new = [mark(1, &[(70, 79)])?, mark(5, &[(80, 89)])?];
    keep(&*store, video.id, 0, 3, &new).await?;
    let found = listed(&*store).await?;
    let states: Vec<_> = found
        .iter()
        .map(|mark| (mark.found.id.uuid().as_u128(), mark.state))
        .collect();
    let want = vec![
        (1, MarkState::Kept),
        (2, MarkState::Removed),
        (4, MarkState::Waiting),
        (5, MarkState::Waiting),
    ];
    equal(states, want, "what the learner said stays")
}

async fn a_mark_mostly_like_a_saved_one_is_not_added(store: Arc<dyn Store>) -> Outcome {
    let first = filmed(&*store, 1).await?;
    let second = filmed(&*store, 2).await?;
    keep(&*store, first.id, 0, 3, &[mark(1, &[(100, 200)])?]).await?;
    let removed = samples::id(1);
    store
        .set_mark_state(&mine(), removed, MarkState::Removed)
        .await?;
    let mostly = mark(2, &[(120, 220)])?;
    keep(&*store, second.id, 0, 3, std::slice::from_ref(&mostly)).await?;
    equal(ids(&*store).await?, vec![1], "80 of 100 are saved")?;
    let kinds = NewMark {
        kind: MarkKind::Highlight,
        ..mostly
    };
    let less = mark(3, &[(121, 221)])?;
    keep(&*store, second.id, 0, 3, &[kinds, less]).await?;
    equal(ids(&*store).await?, vec![1, 2, 3], "another kind, or 79")?;
    keep(&*store, second.id, 1, 4, &[mark(4, &[(100, 200)])?]).await?;
    equal(ids(&*store).await?, vec![1, 2, 3, 4], "another page")?;
    keep(&*store, second.id, 2, 3, &[mark(5, &[(100, 200)])?]).await?;
    let states = store.video_pages(&mine(), second.id).await?;
    let last = states.last().map(|page| page.state);
    equal(last, Some(PageState::MarksFound), "found, though saved")
}

/// A video whose first page, the page 3 of its book, gave the mark 1.
pub(super) async fn with_one_mark(store: &dyn Store) -> Result<Video, Why> {
    let video = filmed(store, 1).await?;
    keep(store, video.id, 0, 3, &[mark(1, &[(0, 9)])?]).await?;
    Ok(video)
}

async fn a_mark_id_in_use_elsewhere_changes_nothing(store: Arc<dyn Store>) -> Outcome {
    let video = with_one_mark(&*store).await?;
    keep(&*store, video.id, 1, 4, &[mark(2, &[(0, 9)])?]).await?;
    let pages = store.video_pages(&mine(), video.id).await?;
    let marks = listed(&*store).await?;
    let taken = [mark(3, &[(20, 29)])?, mark(1, &[(40, 49)])?];
    let filmed = FilmedPage::new(1, reading(4, &taken, true))?;
    let kept = store.keep_page(&mine(), video.id, &filmed).await;
    refused(kept, &StoreError::Duplicate, "the id of another page")?;
    equal(store.video_pages(&mine(), video.id).await?, pages, "pages")?;
    equal(listed(&*store).await?, marks, "marks")
}

async fn another_learners_marks_are_unknown(store: Arc<dyn Store>) -> Outcome {
    let video = with_one_mark(&*store).await?;
    let marks = listed(&*store).await?;
    let page = FilmedPage::new(0, PageReading::NotReadable)?;
    let kept = store.keep_page(&other(), video.id, &page).await;
    refused(kept, &StoreError::NotFound, "keeping a page of my video")?;
    let read = store.video_pages(&other(), video.id).await;
    refused(read, &StoreError::NotFound, "the pages of my video")?;
    let read = store.marks(&other(), video.book).await;
    refused(read, &StoreError::NotFound, "the marks of my book")?;
    let id = samples::id(1);
    let set = store.set_mark_state(&other(), id, MarkState::Removed).await;
    refused(set, &StoreError::NotFound, "removing my mark")?;
    equal(listed(&*store).await?, marks, "mine")
}
