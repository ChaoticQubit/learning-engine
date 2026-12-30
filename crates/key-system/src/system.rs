use gateway_keys::{KeyError, KeyStore, Secret, checked_provider};
use std::sync::Arc;

use keyring_core::api::CredentialStore;
use keyring_core::{Entry, Error};

/// The keys in the keychain of the system: the login keychain of macOS, the
/// Credential Manager of Windows, the Secret Service of Linux.
pub struct SystemKeys {
    service: String,
}

impl SystemKeys {
    /// `service` is the name the entries are kept under, one for each program.
    pub fn new(service: &str) -> Self {
        Self {
            service: service.to_owned(),
        }
    }

    fn entry(&self, provider: &str) -> Result<Entry, KeyError> {
        let provider = checked_provider(provider)?;
        let store = store().map_err(told)?;
        store.build(&self.service, provider, None).map_err(told)
    }
}

impl KeyStore for SystemKeys {
    fn read(&self, provider: &str) -> Result<Option<Secret>, KeyError> {
        match self.entry(provider)?.get_password() {
            Ok(text) => Secret::new(&text).map(Some),
            Err(Error::NoEntry) => Ok(None),
            Err(why) => Err(told(why)),
        }
    }

    fn keep(&self, provider: &str, key: &Secret) -> Result<(), KeyError> {
        self.entry(provider)?
            .set_password(key.expose())
            .map_err(told)
    }

    fn remove(&self, provider: &str) -> Result<(), KeyError> {
        match self.entry(provider)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(why) => Err(told(why)),
        }
    }
}

#[cfg(target_os = "macos")]
fn store() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(apple_native_keyring_store::keychain::Store::new()?)
}

#[cfg(windows)]
fn store() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(windows_native_keyring_store::Store::new()?)
}

#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
))]
fn store() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(zbus_secret_service_keyring_store::Store::new()?)
}

/// Phones have no store here yet.
#[cfg(any(target_os = "ios", target_os = "android"))]
fn store() -> keyring_core::Result<Arc<CredentialStore>> {
    Err(Error::NoDefaultStore)
}

/// Some errors of the keychain hold the bytes of a key, so none is passed on.
fn told(why: Error) -> KeyError {
    match why {
        Error::NoStorageAccess(_) => KeyError::Locked,
        Error::BadEncoding(_) | Error::BadDataFormat(..) => KeyError::BadKey,
        _ => KeyError::Unavailable,
    }
}
