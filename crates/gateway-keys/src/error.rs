use std::fmt;

/// Why a store of keys could not do what was asked. None holds a key, a name
/// or the words of the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeyError {
    BadName,
    BadKey,
    /// The store is there and does not let the program in.
    Locked,
    Unavailable,
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadName => "that is not the name of a provider",
            Self::BadKey => "that is not a key: it is one line with no spaces",
            Self::Locked => "the keychain of this computer did not let the program in",
            Self::Unavailable => "the keychain of this computer is not available",
        })
    }
}

impl std::error::Error for KeyError {}
