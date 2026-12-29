use gate::Word;
use serde::{Deserialize, Serialize};

/// The protocol both sides speak. A message of another version is refused.
pub const PROTOCOL: u32 = 1;

/// The longest line either side accepts.
pub const MAX_LINE: usize = 8 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub version: u32,
    pub id: u64,
    pub path: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Response {
    pub version: u32,
    pub id: u64,
    pub reply: Reply,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Words(Vec<Word>),
    Failed(String),
}
