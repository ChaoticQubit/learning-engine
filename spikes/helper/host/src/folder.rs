use std::path::{Path, PathBuf};

/// The folder that holds the installed program and its signed record.
#[derive(Debug, Clone)]
pub struct Folder {
    root: PathBuf,
}

impl Folder {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The signature and manifest of the installed version, in one file.
    pub fn record(&self) -> PathBuf {
        self.root.join("installed")
    }

    pub fn programs(&self) -> PathBuf {
        self.root.join("programs")
    }

    /// Where the program with this hash and name lives.
    pub fn program(&self, sha256: &str, name: &str) -> PathBuf {
        self.programs().join(sha256).join(name)
    }
}
