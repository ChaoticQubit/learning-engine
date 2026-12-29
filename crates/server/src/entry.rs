use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use contract::KEY_ADDRESS;

use crate::key::Key;

/// The page that leads the learner to the program with its key. The key stands
/// in this file only, never in the arguments of a process. It goes when this is
/// dropped.
pub(crate) struct Entry(PathBuf);

impl Entry {
    pub(crate) fn write(path: PathBuf, address: SocketAddr, key: &Key) -> Result<Self, String> {
        let at = path.display();
        let link = format!("http://{address}/{KEY_ADDRESS}{}", key.text());
        let page = format!(
            "<!doctype html>\n<meta charset=\"utf-8\">\n<title>Study app</title>\n\
             <meta http-equiv=\"refresh\" content=\"0; url={link}\">\n\
             <p><a href=\"{link}\">Open the study app</a></p>\n"
        );
        let written = remove(&path)
            .and_then(|()| new_for_owner(&path))
            .and_then(|mut file| file.write_all(page.as_bytes()));
        written.map_err(|why| format!("cannot write {at}: {why}"))?;
        Ok(Self(path))
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        if let Err(why) = remove(&self.0) {
            let at = self.0.display();
            _ = writeln!(io::stderr(), "cannot remove {at}: {why}");
        }
    }
}

/// Takes the page away. That there is none is as good.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(why) if why.kind() != ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

fn new_for_owner(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}
