use std::fs::File;
use std::io;

/// Names a file that a trial program locks for as long as it lives.
pub const LIFE_LOCK: &str = "HELPER_LIFE_LOCK";

/// Locks the named file, so a test can see whether the process is still there.
pub fn hold_life_lock() -> io::Result<Option<File>> {
    let Some(path) = std::env::var_os(LIFE_LOCK) else {
        return Ok(None);
    };
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    file.lock()?;
    Ok(Some(file))
}
