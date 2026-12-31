use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

const NAME: &str = "learning-engine";

/// The data folder, held by this program alone for as long as this lives. The
/// system lets go of it when the program ends, however it ends.
pub(crate) struct DataFolder {
    path: PathBuf,
    _lock: File,
}

impl DataFolder {
    /// Makes the folder when it is missing and closes it to other users.
    pub(crate) fn claim(path: &Path) -> Result<Self, String> {
        let at = path.display();
        close_to_others(path).map_err(|why| format!("cannot use the folder {at}: {why}"))?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.join("lock"))
            .map_err(|why| format!("cannot use the folder {at}: {why}"))?;
        match lock.try_lock() {
            Ok(()) => Ok(Self {
                path: path.to_owned(),
                _lock: lock,
            }),
            Err(TryLockError::WouldBlock) => {
                Err(format!("another server is already using the folder {at}"))
            }
            Err(TryLockError::Error(why)) => Err(format!("cannot lock the folder {at}: {why}")),
        }
    }

    pub(crate) fn database(&self) -> PathBuf {
        self.path.join("learning.db")
    }

    /// Where files of videos are while they are worked on.
    pub(crate) fn videos(&self) -> PathBuf {
        self.path.join("videos")
    }

    /// The page with the key, there only while the program runs.
    pub(crate) fn page(&self) -> PathBuf {
        self.path.join("open.html")
    }
}

#[cfg(unix)]
fn close_to_others(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::create_dir_all(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

/// The folders of a Windows profile are closed to other users already.
#[cfg(not(unix))]
fn close_to_others(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

/// Where this system keeps the data of a program.
pub(crate) fn usual_folder() -> Result<PathBuf, String> {
    let named = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let base = if cfg!(windows) {
        named("APPDATA")
    } else if cfg!(target_os = "macos") {
        named("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        let given = named("XDG_DATA_HOME").filter(|path| path.is_absolute());
        given.or_else(|| named("HOME").map(|home| home.join(".local/share")))
    };
    let base = base.filter(|path| path.is_absolute());
    let base = base.ok_or("no data folder is known, give one with --data")?;
    Ok(base.join(NAME))
}
