use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use gateway_video::{Video, VideoError, VideoReader};

use crate::Limits;
use crate::arguments::{self, Source};
use crate::container::{Container, HEAD};
use crate::facts::{Facts, MOST_TEXT};
use crate::ffmpeg_video::FfmpegVideo;
use crate::running::Running;

/// Reads videos with the `ffmpeg` and `ffprobe` found at two absolute paths.
/// `PATH` is never searched.
pub struct FfmpegVideos {
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
    limits: Limits,
}

impl FfmpegVideos {
    pub fn new(ffmpeg: PathBuf, ffprobe: PathBuf, limits: Limits) -> Self {
        let limits = limits.no_larger_than_the_most();
        Self {
            ffmpeg,
            ffprobe,
            limits,
        }
    }

    fn probe(&self, source: &Source<'_>) -> Result<Facts, VideoError> {
        let command = arguments::probe(&self.ffprobe, source);
        let mut running = Running::start(command, MOST_TEXT + 1, self.limits.wait)?;
        let said = running.next()?.unwrap_or_default();
        if said.len() > MOST_TEXT || !running.succeeded()? {
            return Err(VideoError::Damaged);
        }
        Facts::read(&said, self.limits)
    }
}

impl VideoReader for FfmpegVideos {
    fn open(&self, file: &Path) -> Result<Box<dyn Video>, VideoError> {
        let container = container_of(file)?;
        let source = Source {
            file,
            container,
            side: self.limits.side,
        };
        let facts = self.probe(&source)?;
        Ok(Box::new(FfmpegVideo {
            ffmpeg: self.ffmpeg.clone(),
            file: file.to_owned(),
            container,
            facts,
            limits: self.limits,
        }))
    }
}

/// Only a plain file is opened: a pipe or a device can be read without end.
fn container_of(file: &Path) -> Result<Container, VideoError> {
    let plain = fs::metadata(file).is_ok_and(|found| found.is_file());
    if !plain {
        return Err(VideoError::Failed);
    }
    let mut head = Vec::new();
    File::open(file)
        .and_then(|file| file.take(HEAD).read_to_end(&mut head))
        .map_err(|_| VideoError::Failed)?;
    Container::of(&head).ok_or(VideoError::Damaged)
}
