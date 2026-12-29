use std::collections::HashMap;
use std::time::Duration;

use gateway_video::VideoError;

use crate::Limits;

/// What `ffprobe` said of a video, with the sides as the picture is shown.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facts {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) length: Duration,
}

/// Far more than the few lines that are asked for.
pub(crate) const MOST_TEXT: usize = 64 * 1024;

impl Facts {
    pub(crate) fn read(said: &[u8], limits: Limits) -> Result<Self, VideoError> {
        let said = std::str::from_utf8(said).map_err(|_| VideoError::Damaged)?;
        let said: HashMap<_, _> = said
            .lines()
            .filter_map(|line| line.split_once('='))
            .collect();
        if !said.contains_key("codec_name") && !said.contains_key("width") {
            return Err(VideoError::NoPicture);
        }
        no_more_than_allowed(&said, limits)?;
        let width = side(&said, "width", limits)?;
        let height = side(&said, "height", limits)?;
        let turned = said
            .get("rotation")
            .and_then(|angle| angle.parse::<i64>().ok())
            .is_some_and(|angle| angle.rem_euclid(180) == 90);
        let (width, height) = if turned {
            (height, width)
        } else {
            (width, height)
        };
        Ok(Self {
            width,
            height,
            length: length(&said, limits)?,
        })
    }

    /// The sides with the longest no longer than `longest`.
    pub(crate) fn fitted(self, longest: u32) -> (u32, u32) {
        let long = self.width.max(self.height);
        if long <= longest {
            return (self.width, self.height);
        }
        let fit = |side: u32| {
            let scaled =
                (u64::from(side) * u64::from(longest) + u64::from(long / 2)) / u64::from(long);
            u32::try_from(scaled).map_or(longest, |scaled| scaled.max(1))
        };
        (fit(self.width), fit(self.height))
    }
}

/// A file of a few bytes can say it holds millions of frames or many tracks,
/// which the programs make lists for.
fn no_more_than_allowed(said: &HashMap<&str, &str>, limits: Limits) -> Result<(), VideoError> {
    let number = |name: &str| said.get(name).and_then(|held| held.parse::<u64>().ok());
    let tracks = number("nb_streams").ok_or(VideoError::Damaged)?;
    let frames = number("nb_frames").unwrap_or(0);
    if tracks > u64::from(limits.tracks) || frames > limits.frames {
        return Err(VideoError::TooLarge);
    }
    Ok(())
}

fn side(said: &HashMap<&str, &str>, name: &str, limits: Limits) -> Result<u32, VideoError> {
    let side = said.get(name).and_then(|side| side.parse::<u32>().ok());
    match side {
        None | Some(0) => Err(VideoError::Damaged),
        Some(side) if side > limits.side => Err(VideoError::TooLarge),
        Some(side) => Ok(side),
    }
}

fn length(said: &HashMap<&str, &str>, limits: Limits) -> Result<Duration, VideoError> {
    let seconds = said
        .get("duration")
        .and_then(|time| time.parse::<f64>().ok());
    let seconds = seconds.filter(|time| time.is_finite() && *time > 0.0);
    let seconds = seconds.ok_or(VideoError::Damaged)?;
    if seconds > limits.length.as_secs_f64() {
        return Err(VideoError::TooLarge);
    }
    Duration::try_from_secs_f64(seconds).map_err(|_| VideoError::Damaged)
}
