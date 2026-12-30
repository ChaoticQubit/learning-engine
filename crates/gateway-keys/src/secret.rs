use std::fmt;

use crate::error::KeyError;

/// The longest key, in bytes. The keychain of Windows holds no more than 2560.
pub const MOST_KEY: usize = 1024;

/// The key of a paid provider. Nothing of it is ever printed.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    /// White space around the key is no part of it.
    pub fn new(text: &str) -> Result<Self, KeyError> {
        let text = text.trim();
        let printed = text.bytes().all(|byte| byte.is_ascii_graphic());
        if text.is_empty() || text.len() > MOST_KEY || !printed {
            return Err(KeyError::BadKey);
        }
        Ok(Self(text.to_owned()))
    }

    /// The key itself, for the request that needs it and for no message.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(hidden)")
    }
}
