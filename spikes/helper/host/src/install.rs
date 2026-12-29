use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use ed25519_dalek::VerifyingKey;
use tempfile::{NamedTempFile, TempPath};

use crate::record::Signed;
use crate::{Folder, InstallError, Manifest, Version, installed, verify};

/// Installs `manifest.json`, `manifest.sig` and the named program from `source`.
/// A refusal leaves the installed version as it was.
pub fn install(
    folder: &Folder,
    key: &VerifyingKey,
    source: &Path,
) -> Result<Manifest, InstallError> {
    let signed = Signed::from_source(source, key)?;
    let manifest = &signed.manifest;
    not_older(folder, key, manifest.acceptable()?)?;
    fs::create_dir_all(folder.root())?;
    let staged = stage(folder, &source.join(&manifest.program), manifest.size)?;
    verify::matches(&staged, manifest)?;
    place(folder, staged, manifest)?;
    signed.store(folder)?;
    drop_others(folder, &manifest.sha256)?;
    Ok(signed.manifest)
}

fn not_older(folder: &Folder, key: &VerifyingKey, new: Version) -> Result<(), InstallError> {
    let old = installed(folder, key)?.and_then(|old| Version::parse(&old.version));
    match old {
        Some(old) if new < old => Err(InstallError::Older),
        _ => Ok(()),
    }
}

/// Copies at most one byte over the promised size into the folder itself,
/// so that what is checked is what gets moved.
fn stage(folder: &Folder, from: &Path, size: u64) -> io::Result<TempPath> {
    let mut staged = NamedTempFile::new_in(folder.root())?;
    let mut source = File::open(from)?.take(size.saturating_add(1));
    io::copy(&mut source, &mut staged)?;
    make_executable(staged.as_file())?;
    staged.as_file().sync_all()?;
    Ok(staged.into_temp_path())
}

#[cfg(unix)]
fn make_executable(file: &File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_file: &File) -> io::Result<()> {
    Ok(())
}

/// Moves the staged file to a folder named by its hash. A good copy that is
/// already there stays, because Windows cannot replace a running program.
fn place(folder: &Folder, staged: TempPath, manifest: &Manifest) -> io::Result<()> {
    let target = folder.program(&manifest.sha256, &manifest.program);
    if verify::matches(&target, manifest).is_ok() {
        return Ok(());
    }
    fs::create_dir_all(folder.programs().join(&manifest.sha256))?;
    staged.persist(target).map_err(|failed| failed.error)
}

/// Deletes replaced versions. One that still runs stays until the next install.
fn drop_others(folder: &Folder, keep: &str) -> io::Result<()> {
    for entry in fs::read_dir(folder.programs())? {
        let entry = entry?;
        if entry.file_name() != keep && fs::remove_dir_all(entry.path()).is_err() {
            eprintln!(
                "an older program is still in use: {}",
                entry.path().display()
            );
        }
    }
    Ok(())
}
