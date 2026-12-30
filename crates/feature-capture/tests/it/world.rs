use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use contract::{BookId, CaptureId, PageIndex, Scope, Timestamp};
use feature_capture::{Capture, Parts, Ran, new_job};
use gateway_store::{
    Book, ContentHash, FileStore, Job, JobStore, LibraryStore, MarkStore, PageText, Video,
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

/// Three pages lying still one after another.
pub(crate) fn shots() -> Vec<Shot> {
    let still = |page| Shot {
        page,
        tenths: 7,
        ..Shot::default()
    };
    vec![still(2), still(0), still(4)]
}

#[derive(Clone)]
pub(crate) struct World {
    pub(crate) store: Arc<MemoryStore>,
    pub(crate) millis: Arc<AtomicI64>,
    pub(crate) folder: PathBuf,
    _keep: Arc<tempfile::TempDir>,
}

impl World {
    pub(crate) async fn with_file(file: Vec<u8>) -> Self {
        let keep = tempfile::tempdir().expect("a folder");
        let world = Self {
            store: Arc::new(MemoryStore::default()),
            millis: Arc::new(AtomicI64::new(1000)),
            folder: keep.path().join("work"),
            _keep: Arc::new(keep),
        };
        world.add_book().await;
        world.add_video(file).await;
        world
    }

    pub(crate) async fn new() -> Self {
        Self::with_file(film(&shots())).await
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

    pub(crate) async fn run(&self) -> Ran {
        let capture = Capture::new(self.parts(self.store.clone(), self.store.clone()));
        capture.run_next().await.expect("the store answers")
    }

    /// Lets the time of any claim run out.
    pub(crate) fn wait(&self) {
        self.millis.fetch_add(10 * 60 * 1000, Ordering::SeqCst);
    }

    pub(crate) async fn job(&self) -> Job {
        let jobs = self.store.jobs(&scope()).await.expect("the jobs");
        jobs.into_iter().next().expect("one job")
    }
}
