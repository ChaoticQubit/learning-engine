use std::fs;
use std::io;
use std::path::Path;

use ed25519_dalek::{Signer, SigningKey};
use host::{Manifest, sha256_hex, system};

/// The file name a program has on this system.
pub fn program_name(stem: &str) -> String {
    format!("{stem}{}", std::env::consts::EXE_SUFFIX)
}

/// Writes a signed manifest and the program it describes into `source`.
pub fn publish(
    source: &Path,
    program: &Path,
    version: &str,
    key: &SigningKey,
) -> io::Result<Manifest> {
    fs::create_dir_all(source)?;
    let name = program_name("reader-program");
    let copy = source.join(&name);
    fs::write(&copy, fs::read(program)?)?;
    let manifest = Manifest {
        program: name,
        version: version.to_owned(),
        system: system(),
        size: fs::metadata(&copy)?.len(),
        sha256: sha256_hex(&copy)?,
    };
    sign(source, &manifest, key)?;
    Ok(manifest)
}

/// Writes the manifest and its signature, whatever the manifest says.
pub fn sign(source: &Path, manifest: &Manifest, key: &SigningKey) -> io::Result<()> {
    let bytes = serde_json::to_vec(manifest)?;
    fs::write(source.join("manifest.sig"), key.sign(&bytes).to_bytes())?;
    fs::write(source.join("manifest.json"), bytes)
}
