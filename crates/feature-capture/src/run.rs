use std::sync::Arc;

use gateway_video::Video;

use crate::book::Book;
use crate::film;
use crate::halt::Halt;
use crate::held::{Held, stop_mark};
use crate::moments::find_moments;
use crate::pages::keep_pages;
use crate::progress::Progress;
use crate::sightings::read_moments;

/// A job with its book made ready and its video opened.
pub(crate) struct Open<'a> {
    pub(crate) held: &'a Held<'a>,
    pub(crate) book: Arc<Book>,
    pub(crate) video: Arc<dyn Video>,
}

/// Takes a video from where its job was left to its end, one saved step at a
/// time.
pub(crate) async fn read_video(held: &Held<'_>, mut progress: Progress) -> Result<(), Halt> {
    if stop_mark(&held.parts.folder, held.video).exists() {
        return Err(Halt::Stopped);
    }
    let saved = held.parts.marks.video(&held.scope, held.video).await?;
    let saved = saved.ok_or(Halt::Gone)?;
    let book = Arc::new(Book::load(held, saved.book).await?);
    held.save(&progress).await?;
    let video = Arc::from(film::open(held, &saved, &progress).await?);
    let open = Open { held, book, video };
    if progress.moments.is_none() {
        progress.moments = Some(find_moments(held, &open.video).await?);
        held.save(&progress).await?;
    }
    read_moments(&open, &mut progress).await?;
    keep_pages(&open, &mut progress).await
}
