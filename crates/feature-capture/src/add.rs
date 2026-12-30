use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

use contract::{BookId, CaptureId, JobId, Scope, VideoCard};
use gateway_store::{ContentHash, StoreError, Video};

use crate::capture::Capture;
use crate::job::new_job;
use crate::upload::Upload;

/// Why a video was not added.
#[derive(Debug, PartialEq, Eq)]
pub enum AddError {
    TooLarge,
    /// The file is no MP4 or MOV.
    NotAVideo,
    /// The file could not be saved in the work folder.
    NotWritten(io::ErrorKind),
    Store(StoreError),
}

impl AddError {
    pub(crate) fn not_written(why: io::Error) -> Self {
        Self::NotWritten(why.kind())
    }
}

impl From<StoreError> for AddError {
    fn from(why: StoreError) -> Self {
        Self::Store(why)
    }
}

impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("the video is too large"),
            Self::NotAVideo => f.write_str("the file is no MP4 or MOV video"),
            Self::NotWritten(why) => write!(f, "the video cannot be saved: {why}"),
            Self::Store(why) => why.fmt(f),
        }
    }
}

impl std::error::Error for AddError {}

impl Capture {
    /// Starts to take the file of a new video of this id.
    pub fn upload(&self, video: CaptureId) -> Result<Upload, AddError> {
        let parts = &self.parts;
        Upload::begin(&parts.folder, video, self.largest).map_err(AddError::not_written)
    }

    /// Adds the video that arrived to a book, with the job that reads it. A
    /// file the book has already gives that video.
    pub async fn add(
        &self,
        scope: &Scope,
        book: BookId,
        mut upload: Upload,
        job: JobId,
    ) -> Result<VideoCard, AddError> {
        self.parts
            .books
            .book(scope, book)
            .await?
            .ok_or(StoreError::NotFound)?;
        let hash = upload.finish()?;
        let added = (self.parts.now)();
        let video = Video {
            id: upload.video,
            book,
            hash,
            added,
            stopped: false,
        };
        if let Some(old) = self.same_file(scope, &video).await? {
            return Ok(card(old));
        }
        self.keep_file(scope, &hash, upload.path.clone()).await?;
        let job = new_job(video.id, job, added);
        let marks = &self.parts.marks;
        match marks.add_video(scope, &video, &[job]).await {
            Err(StoreError::Duplicate) => {
                let first = self.same_file(scope, &video).await?;
                Ok(card(first.ok_or(StoreError::Duplicate)?))
            }
            saved => Ok(saved.map(|()| card(video))?),
        }
    }

    /// The video of the book that has the file of `video` already.
    async fn same_file(&self, scope: &Scope, video: &Video) -> Result<Option<Video>, StoreError> {
        let videos = self.parts.marks.videos(scope, video.book).await?;
        Ok(videos.into_iter().find(|old| old.hash == video.hash))
    }

    /// The store of files takes a file only as a whole, so this holds it in
    /// memory once.
    async fn keep_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        path: PathBuf,
    ) -> Result<(), AddError> {
        let read = tokio::task::spawn_blocking(move || fs::read(path));
        let bytes = read
            .await
            .map_err(|why| AddError::not_written(why.into()))?;
        let bytes = bytes.map_err(AddError::not_written)?.into();
        let files = &self.parts.files;
        Ok(files.put_file(scope, hash, bytes).await?)
    }

    /// The videos of a book, the first added first.
    pub async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<VideoCard>, StoreError> {
        let videos = self.parts.marks.videos(scope, book).await?;
        Ok(videos.into_iter().map(card).collect())
    }
}

fn card(video: Video) -> VideoCard {
    VideoCard {
        id: video.id,
        book: video.book,
        added: video.added,
    }
}
