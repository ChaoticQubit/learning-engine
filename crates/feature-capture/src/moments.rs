use std::sync::Arc;

use capture::{Finder, Thresholds};
use contract::LongestSide;
use gateway_video::{Frames, Sampling, Video};

use crate::capture::Now;
use crate::halt::Halt;
use crate::held::{CLAIM_MILLIS, Held};
use crate::progress::{Moment, Progress};

const PER_SECOND: u32 = 10;
const SIDE: u32 = 960;
/// Frames looked at between two renewals of the claim, fewer when they take
/// longer than [`BATCH_MILLIS`]. One frame can take 30 s.
const BATCH: usize = 100;
const BATCH_MILLIS: i64 = CLAIM_MILLIS / 5;

/// Looks through the whole video for the moments in which a page lies still.
/// It cannot be taken up in the middle, so it only renews the claim meanwhile.
pub(crate) async fn find_moments(
    held: &Held<'_>,
    video: &Arc<dyn Video>,
) -> Result<Vec<Moment>, Halt> {
    let side = LongestSide::new(SIDE).map_err(Halt::failed)?;
    let wanted = Sampling::new(PER_SECOND, side).map_err(Halt::failed)?;
    let mut work = (video.frames(wanted), Finder::new(Thresholds::default()));
    loop {
        let now = held.parts.now.clone();
        let batch = tokio::task::spawn_blocking(move || look(work, &now));
        let (next, more) = batch.await.map_err(Halt::crashed)??;
        work = next;
        if !more {
            break;
        }
        held.save(&Progress::default()).await?;
    }
    let stretches = work.1.finish();
    let moments = (0..).zip(stretches).flat_map(|(stretch, found)| {
        found.moments.into_iter().map(move |moment| Moment {
            at: moment.at,
            sharpness: moment.sharpness as f32,
            stretch,
            seen: None,
        })
    });
    Ok(moments.collect())
}

type Looking = (Frames, Finder);

/// One batch of frames, and whether there may be more.
fn look((mut frames, mut finder): Looking, now: &Now) -> Result<(Looking, bool), Halt> {
    let end = now().as_millis() + BATCH_MILLIS;
    for _ in 0..BATCH {
        if now().as_millis() >= end {
            break;
        }
        let Some(frame) = frames.next() else {
            return Ok(((frames, finder), false));
        };
        let (at, picture) = frame.map_err(Halt::failed)?;
        finder.push(at, &picture).map_err(Halt::failed)?;
    }
    Ok(((frames, finder), true))
}
