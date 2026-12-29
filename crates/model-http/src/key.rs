use std::fmt;

/// The secret of a paid provider. Nothing of it is ever printed.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(secret: String) -> Self {
        Self(secret)
    }

    pub(crate) fn secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(hidden)")
    }
}
