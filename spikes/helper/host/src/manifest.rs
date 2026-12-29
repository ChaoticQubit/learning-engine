use serde::{Deserialize, Serialize};

use crate::{InstallError, Version};

/// What the signer says about one build of the program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub program: String,
    pub version: String,
    pub system: String,
    pub size: u64,
    pub sha256: String,
}

impl Manifest {
    /// Refuses another system, an unreadable version and a name that is a path.
    pub(crate) fn acceptable(&self) -> Result<Version, InstallError> {
        if self.system != system() {
            return Err(InstallError::OtherSystem);
        }
        let version = Version::parse(&self.version).ok_or(InstallError::BadManifest)?;
        if !is_file_name(&self.program) {
            return Err(InstallError::UnsafeName);
        }
        if !is_sha256(&self.sha256) {
            return Err(InstallError::BadManifest);
        }
        Ok(version)
    }
}

fn is_file_name(name: &str) -> bool {
    !name.is_empty() && !name.ends_with(['.', ' ']) && !name.contains(['/', '\\', ':', '\0'])
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// The system this app was built for, such as `macos-aarch64`.
pub fn system() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
