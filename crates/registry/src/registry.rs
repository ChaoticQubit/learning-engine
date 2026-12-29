use std::collections::BTreeMap;
use std::iter;
use std::sync::Arc;

use crate::{OptionId, RegistryError};

/// The options of one gateway, the chosen one and its backups in order.
/// It hands options out and never calls or retries them.
pub struct Registry<T: ?Sized> {
    options: BTreeMap<OptionId, Arc<T>>,
    chosen: Option<OptionId>,
    backups: Vec<OptionId>,
}

impl<T: ?Sized> Registry<T> {
    pub fn new() -> Self {
        Self {
            options: BTreeMap::new(),
            chosen: None,
            backups: Vec::new(),
        }
    }

    /// Adds an option without choosing it. An id that is already plugged in
    /// is refused, never replaced.
    pub fn plug(&mut self, id: OptionId, option: Arc<T>) -> Result<(), RegistryError> {
        if self.options.contains_key(&id) {
            return Err(RegistryError::Duplicate(id));
        }
        self.options.insert(id, option);
        Ok(())
    }

    /// Makes `id` the chosen option and takes it off the backup list.
    /// The option chosen before does not become a backup.
    pub fn choose(&mut self, id: &OptionId) -> Result<(), RegistryError> {
        self.require(id)?;
        self.backups.retain(|backup| backup != id);
        self.chosen = Some(id.clone());
        Ok(())
    }

    /// Replaces the whole backup list. One unknown, repeated or chosen id
    /// refuses the list and keeps the old one.
    pub fn set_backups(&mut self, ids: Vec<OptionId>) -> Result<(), RegistryError> {
        for (position, id) in ids.iter().enumerate() {
            self.check_backup(id, &ids[..position])?;
        }
        self.backups = ids;
        Ok(())
    }

    pub fn current(&self) -> Result<(OptionId, Arc<T>), RegistryError> {
        self.chosen
            .as_ref()
            .and_then(|id| self.entry(id))
            .ok_or(RegistryError::NothingChosen)
    }

    /// The chosen option, then the backups. With nothing chosen this fails,
    /// so a backup is never used on its own. An option that is only
    /// plugged in never appears.
    pub fn in_order(&self) -> Result<Vec<(OptionId, Arc<T>)>, RegistryError> {
        let backups = self.backups.iter().filter_map(|id| self.entry(id));
        Ok(iter::once(self.current()?).chain(backups).collect())
    }

    /// Every plugged id, sorted.
    pub fn ids(&self) -> impl Iterator<Item = &OptionId> {
        self.options.keys()
    }

    fn require(&self, id: &OptionId) -> Result<(), RegistryError> {
        if self.options.contains_key(id) {
            return Ok(());
        }
        Err(RegistryError::Unknown {
            id: id.clone(),
            known: self.ids().cloned().collect(),
        })
    }

    fn check_backup(&self, id: &OptionId, earlier: &[OptionId]) -> Result<(), RegistryError> {
        self.require(id)?;
        if self.chosen.as_ref() == Some(id) {
            return Err(RegistryError::ChosenAsBackup(id.clone()));
        }
        if earlier.contains(id) {
            return Err(RegistryError::RepeatedBackup(id.clone()));
        }
        Ok(())
    }

    fn entry(&self, id: &OptionId) -> Option<(OptionId, Arc<T>)> {
        let option = self.options.get(id)?;
        Some((id.clone(), Arc::clone(option)))
    }
}

impl<T: ?Sized> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}
