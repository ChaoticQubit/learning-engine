use std::{fmt, io};

/// Why the folder refused a manifest or a program.
#[derive(Debug)]
pub enum InstallError {
    BadSignature,
    BadManifest,
    UnsafeName,
    OtherSystem,
    Older,
    WrongSize,
    WrongHash,
    NotInstalled,
    Io(io::Error),
}

impl fmt::Display for InstallError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadSignature => write!(out, "the signature does not fit the manifest"),
            Self::BadManifest => write!(out, "the manifest cannot be understood"),
            Self::UnsafeName => write!(out, "the program name leads outside the folder"),
            Self::OtherSystem => write!(out, "the program is for another system"),
            Self::Older => write!(out, "the version is older than the installed one"),
            Self::WrongSize => write!(out, "the program has another size"),
            Self::WrongHash => write!(out, "the program has another hash"),
            Self::NotInstalled => write!(out, "no program is installed"),
            Self::Io(why) => write!(out, "{why}"),
        }
    }
}

impl std::error::Error for InstallError {}

impl From<io::Error> for InstallError {
    fn from(why: io::Error) -> Self {
        Self::Io(why)
    }
}
