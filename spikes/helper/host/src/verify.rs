use std::fs;
use std::path::{Path, PathBuf};

use ed25519_dalek::VerifyingKey;

use crate::{Folder, InstallError, Manifest, installed, sha256_hex};

/// Refuses a file whose size or hash is not the one the manifest names.
pub(crate) fn matches(file: &Path, manifest: &Manifest) -> Result<(), InstallError> {
    if fs::metadata(file)?.len() != manifest.size {
        return Err(InstallError::WrongSize);
    }
    if sha256_hex(file)? != manifest.sha256 {
        return Err(InstallError::WrongHash);
    }
    Ok(())
}

/// Checks signature, size and hash again and returns the program to start.
pub fn check(folder: &Folder, key: &VerifyingKey) -> Result<PathBuf, InstallError> {
    let manifest = installed(folder, key)?.ok_or(InstallError::NotInstalled)?;
    manifest.acceptable()?;
    let program = folder.program(&manifest.sha256, &manifest.program);
    matches(&program, &manifest)?;
    Ok(program)
}
