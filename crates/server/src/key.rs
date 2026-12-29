use std::fmt::Write;

use subtle::ConstantTimeEq;

/// What a caller must show. It is made new at each start and has no `Debug`
/// form, so that no log or error can hold it.
pub(crate) struct Key(String);

impl Key {
    pub(crate) fn new() -> Result<Self, String> {
        let mut random = [0; 32];
        getrandom::fill(&mut random).map_err(|why| format!("cannot make a key: {why}"))?;
        let mut text = String::new();
        for byte in random {
            write!(text, "{byte:02x}").map_err(|why| format!("cannot make a key: {why}"))?;
        }
        Ok(Self(text))
    }

    /// Takes the same time for every wrong text of one length.
    pub(crate) fn is(&self, said: &[u8]) -> bool {
        self.0.as_bytes().ct_eq(said).into()
    }

    pub(crate) fn text(&self) -> &str {
        &self.0
    }
}
