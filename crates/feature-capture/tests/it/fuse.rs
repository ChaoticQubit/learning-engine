use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use contract::{
    BookId, CaptureId, HighlightId, JobId, Mark, MarkState, Scope, Timestamp, VideoPage,
};
use feature_capture::{Capture, Ran};
use gateway_store::{
    Claim, FilmedPage, Job, JobStore, LibraryStore, MarkStore, NewJob, StoreError, Taken, Video,
    Wanted,
};
use testkit::MemoryStore;

use crate::world::{World, book_id, id, scope, video_id};

/// What happens at one write of a run.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Then {
    /// The program ends: this write and all after it never happen.
    Die,
    /// Another runner takes the job before this write.
    Steal,
    Stop,
    /// The same, and the learner has it read on just before the run ends.
    StopThenTakeUp,
    /// The run of this claim ends just before the learner has it read on.
    End(Claim),
    RemoveBook,
    /// The database says why it refuses this one write.
    Break,
}

/// The store of a world, on which something happens at one write.
pub(crate) struct Fuse {
    world: World,
    at: usize,
    then: Then,
    pub(crate) writes: AtomicUsize,
}

impl Fuse {
    pub(crate) fn new(world: &World, at: usize, then: Then) -> Arc<Self> {
        Arc::new(Self {
            world: world.clone(),
            at,
            then,
            writes: AtomicUsize::new(0),
        })
    }

    pub(crate) fn capture(self: &Arc<Self>) -> Capture {
        Capture::new(self.world.parts(self.clone(), self.clone()))
    }

    fn store(&self) -> &MemoryStore {
        &self.world.store
    }

    async fn write(&self) -> Result<(), StoreError> {
        let number = self.writes.fetch_add(1, Ordering::SeqCst);
        if number >= self.at && self.then == Then::Die {
            return Err(StoreError::Unavailable("the program ended".to_owned()));
        }
        if number != self.at {
            return Ok(());
        }
        match self.then {
            Then::Die | Then::End(_) => {}
            Then::Break => return Err(StoreError::Unavailable("words of a page".to_owned())),
            Then::Steal => self.steal().await?,
            Then::Stop | Then::StopThenTakeUp => {
                let capture = self.world.capture();
                capture.stop(&scope(), video_id()).await?;
            }
            Then::RemoveBook => self.store().remove_book(&scope(), book_id()).await?,
        }
        Ok(())
    }

    async fn steal(&self) -> Result<(), StoreError> {
        self.world.wait();
        let taken = self.world.take().await;
        assert!(taken.is_some(), "the job is taken again");
        Ok(())
    }
}

#[async_trait]
impl JobStore for Fuse {
    async fn add_jobs(&self, scope: &Scope, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError> {
        self.store().add_jobs(scope, jobs).await
    }

    async fn take(
        &self,
        wanted: &Wanted,
        now: Timestamp,
        until: Timestamp,
    ) -> Result<Option<Taken>, StoreError> {
        self.store().take(wanted, now, until).await
    }

    async fn release_claims(&self) -> Result<(), StoreError> {
        self.store().release_claims().await
    }

    async fn save_progress(
        &self,
        claim: Claim,
        progress: &str,
        until: Timestamp,
    ) -> Result<(), StoreError> {
        self.write().await?;
        self.store().save_progress(claim, progress, until).await
    }

    async fn finish(&self, claim: Claim, follow_ups: &[NewJob]) -> Result<(), StoreError> {
        self.write().await?;
        if self.then == Then::StopThenTakeUp {
            let capture = self.world.capture();
            capture.take_up(&scope(), video_id(), id(6)).await?;
        }
        self.store().finish(claim, follow_ups).await
    }

    async fn fail(&self, claim: Claim, message: &str, at: Timestamp) -> Result<(), StoreError> {
        self.write().await?;
        self.store().fail(claim, message, at).await
    }

    async fn retry(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.store().retry(scope, id).await
    }

    async fn cancel(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.store().cancel(scope, id).await
    }

    async fn jobs(&self, scope: &Scope) -> Result<Vec<Job>, StoreError> {
        self.store().jobs(scope).await
    }
}

#[async_trait]
impl MarkStore for Fuse {
    async fn add_video(
        &self,
        scope: &Scope,
        video: &Video,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.store().add_video(scope, video, announce).await
    }

    async fn set_video_stopped(
        &self,
        scope: &Scope,
        video: CaptureId,
        stopped: bool,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        if let Then::End(claim) = self.then {
            self.store().finish(claim, &[]).await?;
        }
        self.store()
            .set_video_stopped(scope, video, stopped, announce)
            .await
    }

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.store().video(scope, id).await
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.store().videos(scope, book).await
    }

    async fn keep_page(
        &self,
        scope: &Scope,
        video: CaptureId,
        page: &FilmedPage,
    ) -> Result<(), StoreError> {
        self.write().await?;
        self.store().keep_page(scope, video, page).await
    }

    async fn video_pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, StoreError> {
        self.store().video_pages(scope, video).await
    }

    async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, StoreError> {
        self.store().marks(scope, book).await
    }

    async fn set_mark_state(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), StoreError> {
        self.store().set_mark_state(scope, mark, state).await
    }

    async fn remove_video(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
        self.store().remove_video(scope, video).await
    }
}

/// A short world whose video the learner stopped at the `at`th write.
pub(crate) async fn stopped_at(at: usize) -> World {
    halted(at, Then::Stop).await
}

/// The same for whatever stops it.
pub(crate) async fn halted(at: usize, then: Then) -> World {
    let world = World::short().await;
    let ran = Fuse::new(&world, at, then).capture().run_next().await;
    assert_eq!(ran, Ok(Ran::Stopped), "write {at}");
    world
}
