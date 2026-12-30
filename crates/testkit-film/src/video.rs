use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use contract::{Grey, Picture};
use gateway_video::{Frames, Sampling, Video, VideoError, VideoReader};

use super::shot::HEAD;
use super::{Shot, picture};

/// The tenths of a second a page takes to turn.
const TURN: u32 = 4;

/// Reads the files that [`film`](super::film) makes. The frames are those of a
/// video of 450 by 280 pixels with ten a second, and nothing else is drawn.
#[derive(Debug, Default)]
pub struct DrawnVideos;

impl VideoReader for DrawnVideos {
    fn open(&self, file: &Path) -> Result<Box<dyn Video>, VideoError> {
        let text = fs::read_to_string(file).map_err(|_| VideoError::Damaged)?;
        let body = text.strip_prefix(HEAD).ok_or(VideoError::Damaged)?;
        let shots: Result<Vec<Shot>, ()> = body.lines().map(str::parse).collect();
        let shots = shots.map_err(|()| VideoError::Damaged)?;
        Ok(Box::new(Drawn(shots.into())))
    }
}

struct Drawn(Arc<[Shot]>);

/// Where a shot of `shots` stands in it.
fn place(shots: &[Shot], shot: &Shot) -> usize {
    let found = shots.iter().position(|one| std::ptr::eq(one, shot));
    found.expect("a shot of this video")
}

impl Drawn {
    /// What the camera sees at a tenth of a second: a page, or a turn.
    fn at(shots: &[Shot], tenth: u32) -> Option<&Shot> {
        let mut start = 0;
        shots.iter().find(|shot| {
            let found = (start..start + shot.tenths).contains(&tenth);
            start += shot.tenths + TURN;
            found
        })
    }

    fn tenths(&self) -> u32 {
        let shown: u32 = self.0.iter().map(|shot| shot.tenths + TURN).sum();
        shown.saturating_sub(TURN)
    }
}

impl Video for Drawn {
    fn length(&self) -> Duration {
        Duration::from_millis(u64::from(self.tenths()) * 100)
    }

    fn frames(&self, wanted: Sampling) -> Frames {
        let (rate, side) = (wanted.per_second(), wanted.longest_side().get());
        assert!(rate == 10, "drawn at ten frames a second, not {rate}");
        assert!(side >= 450, "drawn with a longest side of 450, not {side}");
        let shots = self.0.clone();
        let still: Vec<Picture<Grey>> = shots
            .iter()
            .map(|shot| picture::frame(&picture::still(shot)))
            .collect();
        Box::new((0..self.tenths()).map(move |tenth| {
            let at = Duration::from_millis(u64::from(tenth) * 100);
            let frame = match Drawn::at(&shots, tenth) {
                Some(shot) => still[place(&shots, shot)].clone(),
                None => picture::turning(tenth),
            };
            Ok((at, frame))
        }))
    }

    fn still(&self, at: Duration) -> Result<Picture, VideoError> {
        let tenth = u32::try_from(at.as_millis() / 100).map_err(|_| VideoError::Failed)?;
        let turning = Shot {
            blank: true,
            ..Shot::default()
        };
        Ok(picture::still(
            Drawn::at(&self.0, tenth).unwrap_or(&turning),
        ))
    }
}
