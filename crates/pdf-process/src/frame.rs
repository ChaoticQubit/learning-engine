//! A message is its length in 4 bytes, then its bytes.

use std::io::{self, Read, Write};
use std::iter::repeat_n;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) fn write(to: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    let length = u32::try_from(bytes.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
    to.write_all(&length.to_le_bytes())?;
    to.write_all(bytes)?;
    to.flush()
}

pub(crate) fn write_value(to: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    write(to, &serde_json::to_vec(value)?)
}

/// The next message, refused before memory is taken when it is over `most`.
pub(crate) fn read(from: &mut impl Read, most: usize) -> io::Result<Vec<u8>> {
    let length = length(from, most)?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length)?;
    from.take(length as u64).read_to_end(&mut bytes)?;
    if bytes.len() != length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

pub(crate) fn read_value<T: DeserializeOwned>(from: &mut impl Read, most: usize) -> io::Result<T> {
    Ok(serde_json::from_slice(&read(from, most)?)?)
}

/// Like [`read`], into memory that can be shared without a second copy.
pub(crate) fn read_shared(from: &mut impl Read, most: usize) -> io::Result<Arc<[u8]>> {
    let length = length(from, most)?;
    let mut bytes: Arc<[u8]> = repeat_n(0, length).collect();
    let place = Arc::get_mut(&mut bytes).ok_or(io::ErrorKind::Other)?;
    from.read_exact(place)?;
    Ok(bytes)
}

fn length(from: &mut impl Read, most: usize) -> io::Result<usize> {
    let mut length = [0; 4];
    from.read_exact(&mut length)?;
    let length = usize::try_from(u32::from_le_bytes(length)).ok();
    let length = length.filter(|&length| length <= most);
    length.ok_or_else(|| io::ErrorKind::InvalidData.into())
}
