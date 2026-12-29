use std::time::Duration;

use contract::{Grey, Picture};
use gateway_video::VideoError;

use crate::running::Running;

type Frame = (Duration, Picture<Grey>);

/// The grey frames of one run of `ffmpeg`. The size of each follows from what
/// `ffmpeg` was asked, never from the file.
pub(crate) struct SampledFrames {
    running: Option<Result<Running, VideoError>>,
    sides: (u32, u32),
    rate: u32,
    given: u64,
    most: u128,
}

impl SampledFrames {
    pub(crate) fn new(
        running: Result<Running, VideoError>,
        sides: (u32, u32),
        rate: u32,
        most: u128,
    ) -> Self {
        Self {
            running: Some(running),
            sides,
            rate,
            given: 0,
            most,
        }
    }

    fn read(&mut self, running: &mut Running) -> Result<Option<Frame>, VideoError> {
        let Some(pixels) = running.next()? else {
            let good = running.succeeded()? && self.given > 0;
            return good.then_some(None).ok_or(VideoError::Damaged);
        };
        if u128::from(self.given) >= self.most {
            return Err(VideoError::TooLarge);
        }
        let (width, height) = self.sides;
        let picture = Picture::new(width, height, pixels).map_err(|_| VideoError::Failed)?;
        let at = Duration::from_nanos(self.given * 1_000_000_000 / u64::from(self.rate));
        self.given += 1;
        Ok(Some((at, picture)))
    }
}

impl Iterator for SampledFrames {
    type Item = Result<Frame, VideoError>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut running = match self.running.take()? {
            Ok(running) => running,
            Err(why) => return Some(Err(why)),
        };
        let frame = self.read(&mut running).transpose()?;
        if frame.is_ok() {
            self.running = Some(Ok(running));
        }
        Some(frame)
    }
}
