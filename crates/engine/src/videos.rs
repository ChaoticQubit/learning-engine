use std::path::PathBuf;
use std::sync::Arc;

use contract::{
    BookId, CaptureId, Code, HighlightId, JobId, Mark, MarkState, Scope, VideoCard, VideoPage,
    VideoProgress,
};
use feature_capture::{Capture, Parts, Ran};
use gateway_ocr::TextReader;
use gateway_store::{Question, Store, StudyStore};
use gateway_video::VideoReader;
use ocr_apple::AppleReader;
use uuid::Uuid;
use video_ffmpeg::{FfmpegVideos, Limits};

use crate::{Clock, EngineError, VideoUpload};

/// What reading videos needs from this machine.
pub struct VideoTools {
    pub videos: Arc<dyn VideoReader>,
    pub reader: Arc<dyn TextReader>,
    /// A folder of this program for files of videos while they are worked on.
    pub folder: PathBuf,
    /// Why no video can be read here, told before anything is sent.
    pub missing: Option<String>,
}

impl VideoTools {
    /// The video programs found on this machine, `ffmpeg` then `ffprobe`, and
    /// its own reader of text.
    pub fn of_this_machine(folder: PathBuf, programs: Option<(PathBuf, PathBuf)>) -> Self {
        let missing = if !cfg!(target_os = "macos") {
            Some("this system has nothing that reads the text of pictures")
        } else if programs.is_none() {
            Some("ffmpeg and ffprobe are not installed")
        } else {
            None
        };
        let (ffmpeg, ffprobe) = programs.unwrap_or_default();
        Self {
            videos: Arc::new(FfmpegVideos::new(ffmpeg, ffprobe, Limits::default())),
            reader: Arc::<AppleReader>::default(),
            folder,
            missing: missing.map(str::to_owned),
        }
    }
}

/// The videos of marked pages and the marks found in them.
#[derive(Clone)]
pub struct Videos {
    capture: Capture,
    questions: Arc<dyn StudyStore>,
    reader: Arc<dyn TextReader>,
    missing: Option<String>,
}

impl Videos {
    pub(crate) fn new(store: Arc<dyn Store>, clock: Arc<dyn Clock>, tools: VideoTools) -> Self {
        let parts = Parts {
            jobs: store.clone(),
            marks: store.clone(),
            books: store.clone(),
            files: store.clone(),
            videos: tools.videos,
            reader: tools.reader.clone(),
            now: Arc::new(move || clock.now()),
            folder: tools.folder,
        };
        Self {
            capture: Capture::new(parts),
            questions: store,
            reader: tools.reader,
            missing: tools.missing,
        }
    }

    /// Why no video can be read on this machine.
    pub fn missing(&self) -> Option<&str> {
        self.missing.as_deref()
    }

    fn able(&self) -> Result<(), EngineError> {
        match &self.missing {
            Some(why) => Err(EngineError::new(Code::Unavailable, why.clone())),
            None => Ok(()),
        }
    }

    /// Starts to take a video for a book, refused before any byte of it when it
    /// could not be read or the learner has no such book.
    pub async fn upload(&self, scope: &Scope, book: BookId) -> Result<VideoUpload, EngineError> {
        self.able()?;
        self.capture.videos(scope, book).await?;
        let id = CaptureId::from_uuid(Uuid::new_v4());
        Ok(VideoUpload(self.capture.upload(id)?))
    }

    pub async fn add(
        &self,
        scope: &Scope,
        book: BookId,
        upload: VideoUpload,
    ) -> Result<VideoCard, EngineError> {
        let job = JobId::from_uuid(Uuid::new_v4());
        Ok(self.capture.add(scope, book, upload.0, job).await?)
    }

    pub async fn list(&self, scope: &Scope, book: BookId) -> Result<Vec<VideoCard>, EngineError> {
        Ok(self.capture.videos(scope, book).await?)
    }

    pub async fn progress(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<VideoProgress, EngineError> {
        Ok(self.capture.progress(scope, video).await?)
    }

    pub async fn pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, EngineError> {
        Ok(self.capture.pages(scope, video).await?)
    }

    pub async fn stop(&self, scope: &Scope, video: CaptureId) -> Result<(), EngineError> {
        Ok(self.capture.stop(scope, video).await?)
    }

    pub async fn take_up(&self, scope: &Scope, video: CaptureId) -> Result<(), EngineError> {
        self.able()?;
        let job = JobId::from_uuid(Uuid::new_v4());
        Ok(self.capture.take_up(scope, video, job).await?)
    }

    pub async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, EngineError> {
        let mut marks = self.capture.marks(scope, book).await?;
        let questions = self.questions.questions(scope, book).await?;
        for mark in &mut marks {
            mark.questions = naming(&questions, mark.found.id);
        }
        Ok(marks)
    }

    pub async fn set_mark(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), EngineError> {
        Ok(self.capture.set_mark(scope, mark, state).await?)
    }

    pub async fn set_waiting_marks(
        &self,
        scope: &Scope,
        book: BookId,
        state: MarkState,
    ) -> Result<(), EngineError> {
        Ok(self.capture.set_waiting_marks(scope, book, state).await?)
    }

    /// Loads what the first reading of a text would otherwise wait for, which
    /// may take a minute. It blocks its thread.
    pub fn warm_up(&self) {
        let _ready = self.reader.warm_up();
    }

    /// See [`Capture::take_over`]: once, before the first turn.
    pub async fn take_over(&self) -> Result<(), EngineError> {
        Ok(self.capture.take_over().await?)
    }

    /// Reads the next video that waits, to its end.
    pub async fn read_next(&self) -> Result<Ran, EngineError> {
        Ok(self.capture.run_next().await?)
    }
}

fn naming(questions: &[Question], mark: HighlightId) -> u32 {
    let named = |one: &&Question| one.mark == Some(mark);
    let count = questions.iter().filter(named).count();
    u32::try_from(count).unwrap_or(u32::MAX)
}
