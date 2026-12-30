use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use contract::CaptureId;
use gateway_store::ContentHash;
use sha2::{Digest, Sha256};

use crate::add::AddError;
use crate::film::closed_file;

/// The most bytes the file of a video may have. The store of files refuses
/// 1,000,000,001.
pub const LARGEST_VIDEO: u64 = 900_000_000;
/// The bytes that tell what kind of file it is.
const HEAD: usize = 12;

/// Counts the uploads of this program, so that no two write to one file.
static BEGUN: AtomicU64 = AtomicU64::new(0);

/// A video file that is arriving. It goes to a file of its own as it comes,
/// which is removed with it.
pub struct Upload {
    pub(crate) video: CaptureId,
    pub(crate) path: PathBuf,
    file: File,
    hash: Sha256,
    written: u64,
    most: u64,
    head: Vec<u8>,
}

impl Upload {
    pub(crate) fn begin(folder: &Path, video: CaptureId, most: u64) -> io::Result<Self> {
        fs::create_dir_all(folder)?;
        let number = BEGUN.fetch_add(1, Ordering::Relaxed);
        let path = folder.join(format!("upload-{}-{number}", video.uuid()));
        let file = closed_file(&path)?;
        Ok(Self {
            video,
            path,
            file,
            hash: Sha256::new(),
            written: 0,
            most,
            head: Vec::with_capacity(HEAD),
        })
    }

    /// Takes the next bytes. It refuses a file that is too large as soon as it
    /// is, and one that is no MP4 or MOV as soon as its head is there.
    pub fn write(&mut self, bytes: &[u8]) -> Result<(), AddError> {
        self.written = self.written.saturating_add(bytes.len() as u64);
        if self.written > self.most {
            return Err(AddError::TooLarge);
        }
        let missing = HEAD - self.head.len();
        self.head.extend(bytes.iter().take(missing));
        if self.head.len() == HEAD && !is_phone_video(&self.head) {
            return Err(AddError::NotAVideo);
        }
        self.hash.update(bytes);
        self.file.write_all(bytes).map_err(AddError::not_written)
    }

    /// The hash of the whole file.
    pub(crate) fn finish(&mut self) -> Result<ContentHash, AddError> {
        if self.head.len() < HEAD {
            return Err(AddError::NotAVideo);
        }
        let hash = std::mem::take(&mut self.hash);
        Ok(ContentHash::from_bytes(hash.finalize().into()))
    }
}

impl Drop for Upload {
    fn drop(&mut self) {
        let _gone = fs::remove_file(&self.path);
    }
}

/// Whether a file starts as an MP4 or a MOV does: with the name of a first box.
fn is_phone_video(head: &[u8]) -> bool {
    let boxes = [b"ftyp", b"moov", b"mdat", b"wide", b"free", b"skip"];
    let name = head.get(4..8);
    boxes.iter().any(|one| name == Some(&one[..]))
}
