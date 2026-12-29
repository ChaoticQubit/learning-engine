use std::ffi::OsStr;
use std::time::{Duration, Instant};
use std::{fs, io, thread};

use crate::Folder;

const PATIENCE: Duration = Duration::from_secs(5);

/// Deletes everything the install put into the folder, then the folder if empty.
/// The record goes first, so a remove that stops halfway reads as not installed.
pub fn remove(folder: &Folder) -> io::Result<()> {
    insist(|| fs::remove_file(folder.record()))?;
    insist(|| fs::remove_dir_all(folder.programs()))?;
    remove_leftovers(folder)?;
    insist(|| fs::remove_dir(folder.root()))
}

/// Retries for a while: Windows frees a file a moment after its process ends.
fn insist(mut delete: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let end = Instant::now() + PATIENCE;
    loop {
        match delete() {
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(_) if Instant::now() < end => thread::sleep(Duration::from_millis(50)),
            done => return done,
        }
    }
}

/// Deletes staging files that an install left behind when it was killed.
fn remove_leftovers(folder: &Folder) -> io::Result<()> {
    let entries = match fs::read_dir(folder.root()) {
        Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let entry = entry?;
        if entry
            .path()
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(|name| name.starts_with(".tmp"))
        {
            insist(|| fs::remove_file(entry.path()))?;
        }
    }
    Ok(())
}
