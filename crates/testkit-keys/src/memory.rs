use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use gateway_keys::{KeyError, KeyStore, Secret, checked_provider};

/// A way to be wrong, which a case must notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    HoldsFromTheStart,
    ForgetsAtOnce,
    KeepsTheFirst,
    OneForAll,
    KeepsRemoved,
    RefusesToRemoveNothing,
    TakesAnyName,
}

/// A store that lives in memory and is gone with the program.
#[derive(Default)]
pub struct MemoryKeys {
    keys: Mutex<HashMap<String, Secret>>,
    fault: Option<Fault>,
}

impl MemoryKeys {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn broken(fault: Fault) -> Self {
        let made = Secret::new("made-up-old-key").expect("a good key");
        let start = (fault == Fault::HoldsFromTheStart).then_some(made);
        let keys = start.map(|key| (crate::FIRST.to_owned(), key));
        Self {
            keys: Mutex::new(keys.into_iter().collect()),
            fault: Some(fault),
        }
    }

    fn has(&self, fault: Fault) -> bool {
        self.fault == Some(fault)
    }

    fn place(&self, provider: &str) -> Result<String, KeyError> {
        if !self.has(Fault::TakesAnyName) {
            checked_provider(provider)?;
        }
        let shared = self.has(Fault::OneForAll);
        Ok(if shared { "" } else { provider }.to_owned())
    }

    fn keys(&self) -> MutexGuard<'_, HashMap<String, Secret>> {
        self.keys
            .lock()
            .expect("no case panics while it holds this")
    }
}

impl KeyStore for MemoryKeys {
    fn read(&self, provider: &str) -> Result<Option<Secret>, KeyError> {
        let place = self.place(provider)?;
        Ok(self.keys().get(&place).cloned())
    }

    fn keep(&self, provider: &str, key: &Secret) -> Result<(), KeyError> {
        let place = self.place(provider)?;
        if self.has(Fault::ForgetsAtOnce) {
            return Ok(());
        }
        if self.has(Fault::KeepsTheFirst) {
            self.keys().entry(place).or_insert_with(|| key.clone());
        } else {
            self.keys().insert(place, key.clone());
        }
        Ok(())
    }

    fn remove(&self, provider: &str) -> Result<(), KeyError> {
        let place = self.place(provider)?;
        if self.has(Fault::KeepsRemoved) {
            return Ok(());
        }
        let was_there = self.keys().remove(&place).is_some();
        if !was_there && self.has(Fault::RefusesToRemoveNothing) {
            return Err(KeyError::Unavailable);
        }
        Ok(())
    }
}
