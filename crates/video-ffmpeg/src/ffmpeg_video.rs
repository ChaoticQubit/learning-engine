use std::path::PathBuf;
use std::time::Duration;

use contract::{Colour, Picture, PixelKind};
use gateway_video::{Frames, Sampling, Video, VideoError};

use crate::Limits;
use crate::arguments::{self, Output, Part, Source};
use crate::container::Container;
use crate::facts::Facts;
use crate::frames::SampledFrames;
use crate::running::Running;

/// Past the wanted time, for the frame after it to be read.
const MORE_THAN_THE_PICTURE: Duration = Duration::from_secs(10);

pub(crate) struct FfmpegVideo {
    pub(crate) ffmpeg: PathBuf,
    pub(crate) file: PathBuf,
    pub(crate) container: Container,
    pub(crate) facts: Facts,
    pub(crate) limits: Limits,
}

impl FfmpegVideo {
    fn source(&self) -> Source<'_> {
        Source {
            file: &self.file,
            container: self.container,
            side: self.limits.side,
        }
    }
}

impl Video for FfmpegVideo {
    fn length(&self) -> Duration {
        self.facts.length
    }

    /// The frame of time `n / rate` is the last one shown at or before it,
    /// which is what [`Video::still`] gives for that time.
    fn frames(&self, wanted: Sampling) -> Frames {
        let (width, height) = self.facts.fitted(wanted.longest_side().get());
        let rate = wanted.per_second();
        let output = Output {
            filters: format!("fps=fps={rate}:start_time=0:round=up,scale={width}:{height}"),
            pixels: "gray",
        };
        let past_the_limit = self.limits.length + Duration::from_secs(1);
        let part = Part::Start(past_the_limit);
        let mut command = arguments::decode(&self.ffmpeg, &self.source(), part, &output);
        command.arg("pipe:1");
        let size = width as usize * height as usize;
        let running = Running::start(command, size, self.limits.wait);
        let most = self.limits.length.as_nanos() * u128::from(rate) / 1_000_000_000 + 1;
        Box::new(SampledFrames::new(running, (width, height), rate, most))
    }

    fn still(&self, at: Duration) -> Result<Picture, VideoError> {
        if at > self.facts.length {
            return Err(VideoError::Failed);
        }
        let pixels = match self.shown_near(at)? {
            Some(pixels) => pixels,
            None => self.shown_from_the_start(at)?.ok_or(VideoError::Failed)?,
        };
        let (width, height) = (self.facts.width, self.facts.height);
        Picture::new(width, height, pixels).map_err(|_| VideoError::Failed)
    }
}

impl FfmpegVideo {
    /// Reads from the key frame before the second of `at`. A seek goes by the
    /// time of decoding, so it can land after `at`: then nothing comes out.
    fn shown_near(&self, at: Duration) -> Result<Option<Vec<u8>>, VideoError> {
        let from = Duration::from_secs(at.as_secs().saturating_sub(1));
        let part = Part::Near {
            from,
            most: at - from + MORE_THAN_THE_PICTURE,
        };
        self.one_picture(part, at - from, "round=up,select=eq(pts\\,0)")
    }

    fn shown_from_the_start(&self, at: Duration) -> Result<Option<Vec<u8>>, VideoError> {
        let part = Part::Start(self.limits.length + Duration::from_secs(1));
        self.one_picture(part, at, "start_time=0:round=up")
    }

    /// The times are moved so that `at` is 0, and what one frame for each
    /// second shows at 0 is taken.
    fn one_picture(
        &self,
        part: Part,
        at: Duration,
        taken: &str,
    ) -> Result<Option<Vec<u8>>, VideoError> {
        let after = at.as_nanos().div_ceil(1000);
        let (width, height) = (self.facts.width, self.facts.height);
        let output = Output {
            filters: format!(
                "settb=1/1000000,setpts=PTS-{after},fps=fps=1:{taken},scale={width}:{height}"
            ),
            pixels: "rgba",
        };
        let mut command = arguments::decode(&self.ffmpeg, &self.source(), part, &output);
        command.args(["-frames:v", "1", "pipe:1"]);
        let size = width as usize * height as usize * Colour::BYTES_PER_PIXEL as usize;
        only_part(Running::start(command, size, self.limits.wait)?)
    }
}

fn only_part(mut running: Running) -> Result<Option<Vec<u8>>, VideoError> {
    let first = running.next()?;
    let more = first.is_some() && running.next()?.is_some();
    if more {
        return Err(VideoError::Failed);
    }
    if !running.succeeded()? {
        return Err(VideoError::Damaged);
    }
    Ok(first)
}
