use contract::Code;

use crate::error::BackendError;
use crate::refusal::refusal;
use crate::videos::file::{NO_VIDEO, TOO_LARGE};

/// A video on its way to the program, or why it did not get there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sending {
    Going {
        sent: u64,
        total: u64,
    },
    /// The connection broke. The same file can be sent again.
    Broken,
    Refused(String),
}

/// What is left to say once the sending ended.
pub fn after_sending(ended: Result<(), BackendError>) -> Option<Sending> {
    let why = ended.err()?;
    let BackendError::Answered(body) = &why else {
        return Some(Sending::Broken);
    };
    let said = match body.code {
        Code::TooLarge => TOO_LARGE.to_owned(),
        Code::WrongContentType | Code::BadFile => NO_VIDEO.to_owned(),
        _ => refusal(&why),
    };
    Some(Sending::Refused(said))
}

/// How much of a video has arrived.
pub fn sent_words(sent: u64, total: u64) -> String {
    let places = usize::from(total < 10_000_000);
    let part = |bytes: u64| {
        let megabytes = bytes as f64 / 1_000_000.0;
        match bytes {
            0 => "0".to_owned(),
            _ => format!("{megabytes:.places$}"),
        }
    };
    format!("{} of {} MB sent", part(sent), part(total))
}
