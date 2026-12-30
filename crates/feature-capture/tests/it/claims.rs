use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use contract::{Picture, Scope};
use feature_capture::{Capture, Ran};
use gateway_store::{ContentHash, FileStore, StoreError};
use gateway_video::{Frames, Sampling, Video, VideoError, VideoReader};
use testkit::run;
use testkit_film::DrawnVideos;

use crate::world::World;

/// Gives a file so late that another run reads the whole video meanwhile.
struct LateFiles(World);

#[async_trait]
impl FileStore for LateFiles {
    async fn put_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        bytes: Arc<[u8]>,
    ) -> Result<(), StoreError> {
        self.0.store.put_file(scope, hash, bytes).await
    }

    async fn file(&self, scope: &Scope, hash: &ContentHash) -> Result<Arc<[u8]>, StoreError> {
        self.0.wait();
        assert_eq!(self.0.run().await, Ran::Done);
        self.0.store.file(scope, hash).await
    }
}

/// Takes half a minute for each frame, while another run asks for the job.
struct SlowVideos {
    world: World,
    taken: Arc<AtomicBool>,
}

struct Slow {
    video: Box<dyn Video>,
    world: World,
    taken: Arc<AtomicBool>,
}

impl VideoReader for SlowVideos {
    fn open(&self, file: &Path) -> Result<Box<dyn Video>, VideoError> {
        Ok(Box::new(Slow {
            video: DrawnVideos.open(file)?,
            world: self.world.clone(),
            taken: self.taken.clone(),
        }))
    }
}

impl Video for Slow {
    fn length(&self) -> Duration {
        self.video.length()
    }

    fn frames(&self, wanted: Sampling) -> Frames {
        let (world, taken) = (self.world.clone(), self.taken.clone());
        Box::new(self.video.frames(wanted).inspect(move |_| {
            world.millis.fetch_add(30_000, Ordering::SeqCst);
            taken.fetch_or(run(world.take()).is_some(), Ordering::SeqCst);
        }))
    }

    fn still(&self, at: Duration) -> Result<Picture, VideoError> {
        self.video.still(at)
    }
}

#[tokio::test]
async fn a_run_that_lost_its_job_while_it_copied_leaves_no_copy() {
    let world = World::new().await;
    let mut parts = world.parts(world.store.clone(), world.store.clone());
    parts.files = Arc::new(LateFiles(world.clone()));
    assert_eq!(Capture::new(parts).run_next().await, Ok(Ran::Lost));
    assert_eq!(world.files_left(), 0);
}

#[tokio::test]
async fn a_slow_video_keeps_its_claim_from_batch_to_batch() {
    let world = World::new().await;
    let taken = Arc::new(AtomicBool::new(false));
    let mut parts = world.parts(world.store.clone(), world.store.clone());
    parts.videos = Arc::new(SlowVideos {
        world: world.clone(),
        taken: taken.clone(),
    });
    let ran = Capture::new(parts).run_next().await;
    assert!(!taken.load(Ordering::SeqCst), "another run took the job");
    assert_eq!(ran, Ok(Ran::Done));
}
