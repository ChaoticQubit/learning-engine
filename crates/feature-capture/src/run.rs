use std::sync::Arc;

use crate::film;
use crate::halt::Halt;
use crate::held::{Held, stop_mark};
use crate::moments::find_moments;
use crate::progress::Progress;

/// Takes a video from where its job was left to its end, one saved step at a
/// time.
pub(crate) async fn read_video(held: &Held<'_>, mut progress: Progress) -> Result<(), Halt> {
    if stop_mark(&held.parts.folder, held.video).exists() {
        return Err(Halt::Stopped);
    }
    let saved = held.parts.marks.video(&held.scope, held.video).await?;
    let saved = saved.ok_or(Halt::Gone)?;
    held.save(&progress).await?;
    let video = Arc::from(film::open(held, &saved, &progress).await?);
    if progress.moments.is_none() {
        progress.moments = Some(find_moments(held, &video).await?);
        held.save(&progress).await?;
    }
    Ok(())
}
