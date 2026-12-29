use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};
use tempfile::NamedTempFile;

use crate::{Folder, InstallError, Manifest};

const MANIFEST_LIMIT: u64 = 64 * 1024;

/// A manifest whose signature was checked, with the bytes to store it.
pub(crate) struct Signed {
    pub(crate) manifest: Manifest,
    bytes: Vec<u8>,
}

impl Signed {
    /// Checks the signature over the raw bytes before they are parsed.
    fn open(signature: &[u8], manifest: &[u8], key: &VerifyingKey) -> Result<Self, InstallError> {
        let parsed = Signature::from_slice(signature).map_err(|_| InstallError::BadSignature)?;
        key.verify_strict(manifest, &parsed)
            .map_err(|_| InstallError::BadSignature)?;
        let bytes = [signature, manifest].concat();
        let manifest = serde_json::from_slice(manifest).map_err(|_| InstallError::BadManifest)?;
        Ok(Self { manifest, bytes })
    }

    /// Reads `manifest.json` and `manifest.sig` from a download.
    pub(crate) fn from_source(source: &Path, key: &VerifyingKey) -> Result<Self, InstallError> {
        let manifest = read_capped(&source.join("manifest.json"), MANIFEST_LIMIT)?;
        let signature = read_capped(&source.join("manifest.sig"), MANIFEST_LIMIT)?;
        Self::open(&signature, &manifest, key)
    }

    /// Replaces the record of the folder in one rename.
    pub(crate) fn store(&self, folder: &Folder) -> io::Result<()> {
        let mut file = NamedTempFile::new_in(folder.root())?;
        file.write_all(&self.bytes)?;
        file.as_file().sync_all()?;
        file.persist(folder.record())
            .map_err(|failed| failed.error)?;
        Ok(())
    }
}

fn read_capped(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The manifest of the installed version, after its signature was checked again.
pub fn installed(folder: &Folder, key: &VerifyingKey) -> Result<Option<Manifest>, InstallError> {
    let limit = MANIFEST_LIMIT + Signature::BYTE_SIZE as u64;
    let bytes = match read_capped(&folder.record(), limit) {
        Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(None),
        bytes => bytes?,
    };
    let (signature, manifest) = bytes
        .split_at_checked(Signature::BYTE_SIZE)
        .ok_or(InstallError::BadSignature)?;
    Ok(Some(Signed::open(signature, manifest, key)?.manifest))
}
