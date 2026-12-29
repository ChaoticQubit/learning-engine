use std::ffi::OsString;
use std::path::PathBuf;

use crate::data::usual_folder;

const PORT: u16 = 4710;
const HOW: &str = "usage: server [--port NUMBER] [--data FOLDER] [--screens FOLDER]";

/// What the program was started with. No word changes the address it listens on.
pub(crate) struct Options {
    pub(crate) port: u16,
    pub(crate) data: PathBuf,
    pub(crate) screens: Option<PathBuf>,
}

impl Options {
    pub(crate) fn read(mut words: impl Iterator<Item = OsString>) -> Result<Self, String> {
        let (mut port, mut data, mut screens) = (PORT, None, None);
        while let Some(name) = words.next() {
            let value = words.next().ok_or(HOW)?;
            match name.to_str() {
                Some("--port") => port = number(&value)?,
                Some("--data") => data = Some(PathBuf::from(value)),
                Some("--screens") => screens = Some(PathBuf::from(value)),
                _ => return Err(HOW.to_owned()),
            }
        }
        let data = data.map_or_else(usual_folder, Ok)?;
        Ok(Self {
            port,
            data,
            screens,
        })
    }
}

fn number(value: &OsString) -> Result<u16, String> {
    let number = value.to_str().and_then(|text| text.parse().ok());
    number.ok_or_else(|| HOW.to_owned())
}
