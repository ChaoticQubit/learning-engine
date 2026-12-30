use std::sync::atomic::{AtomicU32, Ordering};

use gateway_keys::{KeyError, KeyStore, Secret};
use key_system::SystemKeys;

/// A store under a name that only one test uses, emptied when the test ends.
struct Scratch(SystemKeys);

impl Scratch {
    fn new() -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let service = format!("learning-engine-test-{}-{number}", std::process::id());
        Self(SystemKeys::new(&service))
    }
}

impl KeyStore for Scratch {
    fn read(&self, provider: &str) -> Result<Option<Secret>, KeyError> {
        self.0.read(provider)
    }

    fn keep(&self, provider: &str, key: &Secret) -> Result<(), KeyError> {
        self.0.keep(provider, key)
    }

    fn remove(&self, provider: &str) -> Result<(), KeyError> {
        self.0.remove(provider)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        for provider in [testkit_keys::FIRST, testkit_keys::SECOND] {
            if self.0.remove(provider).is_err() {
                eprintln!("an entry of this test may be left for {provider}");
            }
        }
    }
}

testkit_keys::key_store_tests!(ignored: Scratch::new());

#[test]
fn a_name_that_is_no_provider_is_refused_before_the_keychain_is_asked() {
    let store = SystemKeys::new("learning-engine-test-never-kept");

    assert_eq!(store.read("No Name").err(), Some(KeyError::BadName));
    assert_eq!(store.remove("No Name").err(), Some(KeyError::BadName));
}
