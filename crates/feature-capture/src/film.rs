use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use contract::CaptureId;
use gateway_store::Video as SavedVideo;
use gateway_video::Video;

use crate::halt::Halt;
use crate::held::Held;
use crate::progress::Progress;

/// Opens the video of a job from a copy of its file in the work folder, which
/// is made when it is not there.
pub(crate) async fn open(
    held: &Held<'_>,
    saved: &SavedVideo,
    progress: &Progress,
) -> Result<Box<dyn Video>, Halt> {
    let path = copy_of(&held.parts.folder, saved.id);
    if !path.exists() {
        make_copy(held, saved, progress, &path).await?;
    }
    let videos = held.parts.videos.clone();
    let opened = tokio::task::spawn_blocking(move || videos.open(&path));
    opened.await.map_err(Halt::crashed)?.map_err(Halt::failed)
}

/// Writes to a file of this turn alone, as the turn before may still write.
async fn make_copy(
    held: &Held<'_>,
    saved: &SavedVideo,
    progress: &Progress,
    path: &Path,
) -> Result<(), Halt> {
    let bytes = held.parts.files.file(&held.scope, &saved.hash).await?;
    let partial = path.with_extension(format!("{}.part", held.claim.turn));
    let to = partial.clone();
    let written = tokio::task::spawn_blocking(move || write_closed(&to, &bytes));
    let made = match written.await.map_err(Halt::crashed)? {
        Ok(()) => give_name(held, progress, &partial, path).await,
        Err(why) => Err(not_copied(&why)),
    };
    if made.is_err() {
        let _gone = fs::remove_file(&partial);
    }
    made
}

/// Only the holder of the job gives a copy its name.
async fn give_name(
    held: &Held<'_>,
    progress: &Progress,
    partial: &Path,
    path: &Path,
) -> Result<(), Halt> {
    held.save(progress).await?;
    fs::rename(partial, path).map_err(|why| not_copied(&why))
}

fn not_copied(why: &io::Error) -> Halt {
    Halt::Failed(format!("the video cannot be copied: {}", why.kind()))
}

pub(crate) fn remove_copy(folder: &Path, video: CaptureId) {
    let _gone = fs::remove_file(copy_of(folder, video));
}

/// A copy of this name is complete.
pub(crate) fn copy_of(folder: &Path, video: CaptureId) -> PathBuf {
    folder.join(format!("video-{}", video.uuid()))
}

fn write_closed(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder)?;
    closed_file(path)?.write_all(bytes)
}

/// An empty file that no other user can read.
pub(crate) fn closed_file(path: &Path) -> io::Result<File> {
    let file = File::create(path)?;
    #[cfg(unix)]
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    Ok(file)
}
