//! Videos made with the `ffmpeg` of this machine, for the tests that need it.
//! Those are ignored without `--ignored`, and fail when it is not there.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tempfile::TempDir;
use video_ffmpeg::{FfmpegVideos, Limits};

pub(crate) fn program(name: &str) -> PathBuf {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let folders = std::env::var_os("PATH").expect("PATH");
    std::env::split_paths(&folders)
        .map(|folder| folder.join(&name))
        .find(|found| found.is_file())
        .unwrap_or_else(|| panic!("{name} is not on PATH"))
}

pub(crate) fn videos() -> FfmpegVideos {
    FfmpegVideos::new(program("ffmpeg"), program("ffprobe"), Limits::default())
}

pub(crate) struct Folder(TempDir);

impl Folder {
    pub(crate) fn new() -> Self {
        Self(tempfile::tempdir().expect("a folder"))
    }

    pub(crate) fn path(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    /// Runs `ffmpeg` with `words`, the last of which is the name of the video.
    pub(crate) fn make(&self, words: &str, name: &str) -> PathBuf {
        self.run(words.split_whitespace(), name, &[])
    }

    /// As [`Folder::make`], with a path for each `IN` among the words.
    pub(crate) fn remake(&self, from: &Path, words: &str, name: &str) -> PathBuf {
        let words = words.split_whitespace().map(|word| match word {
            "IN" => from.as_os_str(),
            other => other.as_ref(),
        });
        self.run(words, name, &[])
    }

    pub(crate) fn run(
        &self,
        words: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
        name: &str,
        input: &[u8],
    ) -> PathBuf {
        let made = self.path(name);
        let mut command = Command::new(program("ffmpeg"));
        command.args(["-v", "error", "-y"]).args(words).arg(&made);
        let mut child = command.stdin(Stdio::piped()).spawn().expect("ffmpeg");
        let mut pipe = child.stdin.take().expect("a pipe");
        pipe.write_all(input).expect("ffmpeg takes its input");
        drop(pipe);
        assert!(child.wait().expect("ffmpeg ends").success(), "{name}");
        made
    }
}
