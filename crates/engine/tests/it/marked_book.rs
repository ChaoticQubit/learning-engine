use std::path::Path;
use std::sync::Arc;

use contract::{BookId, HighlightId, MarkState, PageIndex};
use engine::{Engine, VideoTools};
use gateway_store::{FilmedPage, MarkStore, PageReading, Question, StudyStore, Video};
use store_sqlite::SqliteStore;
use testkit::samples::{self, scope};

use crate::add_pdf;

/// A book of one long line with kept marks over the given ranges of it.
pub(crate) struct Marked {
    pub(crate) store: Arc<SqliteStore>,
    pub(crate) book: BookId,
    pub(crate) marks: Vec<HighlightId>,
}

impl Marked {
    /// Adds the book to `engine`, whose database lies in `dir`.
    pub(crate) async fn new(
        engine: &Engine,
        dir: &Path,
        line: &str,
        marks: &[&[(u32, u32)]],
    ) -> Self {
        let learner = scope(1);
        let book = add_pdf(engine, crate::drafting::wide_page(line)).await;
        let store = Arc::new(SqliteStore::open(dir.join("db")).expect("the database"));
        let video: Video = samples::video(1, book);
        let kept = store.add_video(&learner, &video, &[]).await;
        kept.expect("a video");
        let found: Vec<_> = (1..)
            .zip(marks)
            .map(|(number, ranges)| samples::mark(number, ranges).expect("a mark"))
            .collect();
        let reading = PageReading::Read {
            page: PageIndex::new(0),
            marks: found.clone(),
            few_frames: false,
        };
        let filmed = FilmedPage::new(0, reading).expect("a page");
        let kept = store.keep_page(&learner, video.id, &filmed).await;
        kept.expect("a page of a video");
        let marks: Vec<HighlightId> = found.iter().map(|mark| mark.id).collect();
        for &mark in &marks {
            let kept = store.set_mark_state(&learner, mark, MarkState::Kept).await;
            kept.expect("a kept mark");
        }
        Self { store, book, marks }
    }

    pub(crate) async fn questions(&self) -> Vec<Question> {
        let found = self.store.questions(&scope(1), self.book).await;
        found.expect("the questions of the book")
    }
}

/// `engine` with videos switched on, which needs no video program here.
pub(crate) fn with_marks(engine: Engine, dir: &Path) -> Engine {
    engine.with_videos(VideoTools::of_this_machine(dir.join("videos"), None))
}
