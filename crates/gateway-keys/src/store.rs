use crate::error::KeyError;
use crate::secret::Secret;

/// The longest name of a provider, in letters.
pub const MOST_NAME: usize = 32;

/// Where the keys of providers are kept, one for each. Every method takes a
/// name that [`checked_provider`] allows and refuses any other.
pub trait KeyStore: Send + Sync {
    /// `None` when no key is kept for the provider.
    fn read(&self, provider: &str) -> Result<Option<Secret>, KeyError>;

    /// Keeps the key in the place of any kept before.
    fn keep(&self, provider: &str, key: &Secret) -> Result<(), KeyError>;

    /// Removing where no key is kept is no error.
    fn remove(&self, provider: &str) -> Result<(), KeyError>;
}

/// Small letters, digits and `-`, at least one and at most [`MOST_NAME`].
pub fn checked_provider(name: &str) -> Result<&str, KeyError> {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    let good = !name.is_empty() && name.len() <= MOST_NAME && name.bytes().all(plain);
    good.then_some(name).ok_or(KeyError::BadName)
}
