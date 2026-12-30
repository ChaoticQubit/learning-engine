use std::ffi::OsString;
use std::path::PathBuf;

use crate::data::usual_folder;

const PORT: u16 = 4710;
const HOW: &str = "usage: server [--port NUMBER] [--data FOLDER] [--screens FOLDER] \
    [--ollama MODEL] [--ollama-judge MODEL] [--videos] [--open]";

/// What the program was started with. No word changes the address it listens on.
pub(crate) struct Options {
    pub(crate) port: u16,
    pub(crate) data: PathBuf,
    pub(crate) screens: Option<PathBuf>,
    /// The name of a model in the Ollama of this machine.
    pub(crate) ollama: Option<String>,
    /// The one that checks answers in own words, where it is another.
    pub(crate) ollama_judge: Option<String>,
    /// Whether videos of marked pages are taken and read.
    pub(crate) videos: bool,
    /// Whether to open the browser on the app.
    pub(crate) open: bool,
}

impl Options {
    pub(crate) fn read(mut words: impl Iterator<Item = OsString>) -> Result<Self, String> {
        let (mut port, mut data, mut screens) = (PORT, None, None);
        let (mut ollama, mut ollama_judge) = (None, None);
        let (mut open, mut videos) = (false, false);
        while let Some(name) = words.next() {
            if name == "--open" {
                open = true;
                continue;
            }
            if name == "--videos" {
                videos = true;
                continue;
            }
            let value = words.next().ok_or(HOW)?;
            match name.to_str() {
                Some("--port") => port = number(&value)?,
                Some("--data") => data = Some(PathBuf::from(value)),
                Some("--screens") => screens = Some(PathBuf::from(value)),
                Some("--ollama") => ollama = Some(name_of_a_model(value)?),
                Some("--ollama-judge") => ollama_judge = Some(name_of_a_model(value)?),
                _ => return Err(HOW.to_owned()),
            }
        }
        let data = data.map_or_else(usual_folder, Ok)?;
        Ok(Self {
            port,
            data,
            screens,
            ollama,
            ollama_judge,
            videos,
            open,
        })
    }
}

fn number(value: &OsString) -> Result<u16, String> {
    let number = value.to_str().and_then(|text| text.parse().ok());
    number.ok_or_else(|| HOW.to_owned())
}

fn name_of_a_model(value: OsString) -> Result<String, String> {
    let name = value.into_string().ok().filter(|name| !name.is_empty());
    name.ok_or_else(|| HOW.to_owned())
}
