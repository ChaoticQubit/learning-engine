use std::path::{Path, PathBuf};
use std::time::Duration;

use ed25519_dalek::SigningKey;
use host::{Folder, InstallError, Manifest, Remote};

pub(crate) const READER: &str = env!("CARGO_BIN_EXE_reader-program");
pub(crate) const FAULTY: &str = env!("CARGO_BIN_EXE_faulty-program");
pub(crate) const DEAF: &str = env!("CARGO_BIN_EXE_deaf-program");
pub(crate) const APP: &str = env!("CARGO_BIN_EXE_app");
pub(crate) const PAGE: &str = "one two\nthree\n";
pub(crate) const PATIENT: Duration = Duration::from_secs(30);

/// A scratch folder whose path has spaces and letters outside ASCII.
pub(crate) struct Bench {
    dir: tempfile::TempDir,
    pub(crate) key: SigningKey,
}

impl Bench {
    pub(crate) fn new() -> Self {
        let dir = tempfile::Builder::new()
            .prefix("a b ü 語 ")
            .tempdir()
            .expect("scratch folder");
        Self {
            dir,
            key: trial::signing_key(7),
        }
    }

    pub(crate) fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    pub(crate) fn folder(&self) -> Folder {
        Folder::new(self.path("helper folder é"))
    }

    pub(crate) fn publish(&self, program: &str, version: &str) -> (PathBuf, Manifest) {
        let source = self.path(&format!("source {version}"));
        let manifest =
            trial::publish(&source, Path::new(program), version, &self.key).expect("publish");
        (source, manifest)
    }

    pub(crate) fn install_from(&self, source: &Path) -> Result<Manifest, InstallError> {
        host::install(&self.folder(), &self.key.verifying_key(), source)
    }

    pub(crate) fn installed_program(&self, program: &str) {
        let (source, _) = self.publish(program, "1.0.0");
        self.install_from(&source).expect("install");
    }

    pub(crate) fn page(&self, name: &str) -> PathBuf {
        let path = self.path(name);
        std::fs::write(&path, PAGE).expect("page");
        path
    }

    pub(crate) fn remote(&self, limit: Duration) -> Remote {
        Remote::new(self.folder(), self.key.verifying_key(), limit)
    }

    pub(crate) fn key_hex(&self) -> String {
        trial::to_hex(self.key.verifying_key().as_bytes())
    }
}
