use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use contract::CaptureId;
use gateway_store::Video as SavedVideo;
use gateway_video::Video;

use crate::halt::Halt;
use crate::held::Held;

/// Opens the video of a job from a copy of its file in the work folder, which
/// is made when it is not there.
pub(crate) async fn open(held: &Held<'_>, saved: &SavedVideo) -> Result<Box<dyn Video>, Halt> {
    let path = copy_of(&held.parts.folder, saved.id);
    if !path.exists() {
        let bytes = held.parts.files.file(&held.scope, &saved.hash).await?;
        let to = path.clone();
        let written = tokio::task::spawn_blocking(move || write_whole(&to, &bytes));
        written
            .await
            .map_err(Halt::failed)?
            .map_err(|why| Halt::Failed(format!("the video cannot be copied: {}", why.kind())))?;
    }
    let videos = held.parts.videos.clone();
    let opened = tokio::task::spawn_blocking(move || videos.open(&path));
    opened.await.map_err(Halt::failed)?.map_err(Halt::failed)
}

pub(crate) fn remove_copy(folder: &Path, video: CaptureId) {
    let copy = copy_of(folder, video);
    for path in [copy.with_extension("part"), copy] {
        let _gone = fs::remove_file(path);
    }
}

fn copy_of(folder: &Path, video: CaptureId) -> PathBuf {
    folder.join(format!("video-{}", video.uuid()))
}

/// A copy that is there is complete: it gets its name when all of it is written.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let partial = path.with_extension("part");
    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder)?;
    closed_file(&partial)?.write_all(bytes)?;
    fs::rename(&partial, path)
}

/// An empty file that no other user can read.
fn closed_file(path: &Path) -> io::Result<File> {
    let file = File::create(path)?;
    #[cfg(unix)]
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    Ok(file)
}
