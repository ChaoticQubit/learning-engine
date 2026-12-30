use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use contract::{BookId, CaptureId, Mark, PageIndex, Scope, Timestamp, VideoPage};
use feature_capture::{Capture, Parts, Ran, kind, new_job};
use gateway_store::{
    Book, Claim, ContentHash, FileStore, Job, JobStore, LibraryStore, MarkStore, PageText, Video,
    Wanted,
};
use testkit::MemoryStore;
use testkit_film::{DrawnReader, DrawnVideos, Shot, drawn_text, film};
use uuid::Uuid;

/// The book has these pages. A shot of a later one shows a page it lacks.
pub(crate) const PAGES: u32 = 6;

pub(crate) fn id<T>(number: u128) -> contract::Id<T> {
    contract::Id::from_uuid(Uuid::from_u128(number))
}

pub(crate) fn scope() -> Scope {
    Scope {
        tenant: id(1),
        learner: id(2),
    }
}

pub(crate) const BOOK: u128 = 3;
pub(crate) const VIDEO: u128 = 4;

pub(crate) fn book_id() -> BookId {
    id(BOOK)
}

pub(crate) fn video_id() -> CaptureId {
    id(VIDEO)
}

/// Pages with underlines, one without, one the book lacks, an empty one, and
/// one that is filmed twice.
pub(crate) fn shots() -> Vec<Shot> {
    let marked = |page, underlines: &[[u32; 3]]| Shot {
        page,
        tenths: 20,
        underlines: underlines.to_vec(),
        ..Shot::default()
    };
    let blank = Shot {
        blank: true,
        tenths: 20,
        ..Shot::default()
    };
    vec![
        marked(2, &[[1, 1, 3], [5, 0, 2]]),
        marked(0, &[[2, 2, 4]]),
        marked(9, &[[2, 2, 4]]),
        blank,
        marked(4, &[]),
        marked(2, &[[1, 1, 3], [5, 0, 2]]),
    ]
}

#[derive(Clone)]
pub(crate) struct World {
    pub(crate) store: Arc<MemoryStore>,
    pub(crate) millis: Arc<AtomicI64>,
    pub(crate) folder: PathBuf,
    _keep: Arc<tempfile::TempDir>,
}

impl World {
    /// A world with the book and no video.
    pub(crate) async fn empty() -> Self {
        let keep = tempfile::tempdir().expect("a folder");
        let world = Self {
            store: Arc::new(MemoryStore::default()),
            millis: Arc::new(AtomicI64::new(1000)),
            folder: keep.path().join("work"),
            _keep: Arc::new(keep),
        };
        world.add_book().await;
        world
    }

    pub(crate) async fn with_file(file: Vec<u8>) -> Self {
        let world = Self::empty().await;
        world.add_video(file).await;
        world
    }

    pub(crate) async fn new() -> Self {
        Self::with_file(film(&shots())).await
    }

    /// A video short enough to be read once for every write of a run.
    pub(crate) async fn short() -> Self {
        let mut shots = shots();
        shots.truncate(3);
        shots.iter_mut().for_each(|shot| shot.tenths = 7);
        Self::with_file(film(&shots)).await
    }

    async fn add_book(&self) {
        let book = Book {
            id: book_id(),
            title: "drawn".to_owned(),
            hash: ContentHash::from_bytes([1; 32]),
            added: Timestamp::from_millis(0),
        };
        let pages: Vec<PageText> = (0..PAGES)
            .map(|page| PageText {
                page: PageIndex::new(page),
                text: drawn_text(page),
            })
            .collect();
        let added = self.store.add_book(&scope(), &book, &pages, &[]).await;
        added.expect("the book is added");
    }

    async fn add_video(&self, file: Vec<u8>) {
        let hash = ContentHash::from_bytes([2; 32]);
        let put = self.store.put_file(&scope(), &hash, file.into()).await;
        put.expect("the file is kept");
        let video = Video {
            id: video_id(),
            book: book_id(),
            hash,
            added: Timestamp::from_millis(0),
            stopped: false,
        };
        let job = new_job(video.id, id(5), video.added);
        let added = self.store.add_video(&scope(), &video, &[job]).await;
        added.expect("the video is added");
    }

    pub(crate) fn parts(&self, jobs: Arc<dyn JobStore>, marks: Arc<dyn MarkStore>) -> Parts {
        let millis = self.millis.clone();
        Parts {
            jobs,
            marks,
            books: self.store.clone(),
            files: self.store.clone(),
            videos: Arc::new(DrawnVideos),
            reader: Arc::new(DrawnReader),
            now: Arc::new(move || Timestamp::from_millis(millis.load(Ordering::SeqCst))),
            folder: self.folder.clone(),
        }
    }

    pub(crate) fn capture(&self) -> Capture {
        Capture::new(self.parts(self.store.clone(), self.store.clone()))
    }

    pub(crate) async fn run(&self) -> Ran {
        self.capture().run_next().await.expect("the store answers")
    }

    /// How many files are in the work folder.
    pub(crate) fn files_left(&self) -> usize {
        let left = std::fs::read_dir(&self.folder).map(Iterator::count);
        left.expect("the folder")
    }

    /// Takes the job as another run would.
    pub(crate) async fn take(&self) -> Option<Claim> {
        let wanted = Wanted {
            events: false,
            kinds: vec![kind()],
        };
        let now = Timestamp::from_millis(self.millis.load(Ordering::SeqCst));
        let taken = self.store.take(&wanted, now, now).await;
        taken.expect("the jobs").map(|taken| taken.claim)
    }

    /// Lets the time of any claim run out.
    pub(crate) fn wait(&self) {
        self.millis.fetch_add(10 * 60 * 1000, Ordering::SeqCst);
    }

    pub(crate) async fn found(&self) -> (Vec<VideoPage>, Vec<Mark>) {
        self.found_in(video_id()).await
    }

    pub(crate) async fn found_in(&self, video: CaptureId) -> (Vec<VideoPage>, Vec<Mark>) {
        let pages = self.store.video_pages(&scope(), video).await;
        let marks = self.store.marks(&scope(), book_id()).await;
        (pages.expect("the video"), marks.expect("the book"))
    }

    /// Reads a video of these shots to its end.
    pub(crate) async fn read(shots: &[Shot]) -> (Vec<VideoPage>, Vec<Mark>) {
        let world = Self::with_file(film(shots)).await;
        assert_eq!(world.run().await, Ran::Done);
        world.found().await
    }

    pub(crate) async fn stopped(&self) -> bool {
        let saved = self.store.video(&scope(), video_id()).await;
        saved.expect("the store").expect("the video").stopped
    }

    pub(crate) async fn job(&self) -> Job {
        let jobs = self.store.jobs(&scope()).await.expect("the jobs");
        jobs.into_iter().next().expect("one job")
    }
}
