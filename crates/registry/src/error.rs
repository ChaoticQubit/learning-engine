use std::fmt;

use crate::OptionId;

/// Text that is not a well formed option id, kept so the person who
/// edited the settings can find it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidOptionId {
    pub text: String,
}

impl fmt::Display for InvalidOptionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid option id {:?}: use 1 to {} small letters, digits and single hyphens between them",
            self.text,
            OptionId::MAX_LEN
        )
    }
}

impl std::error::Error for InvalidOptionId {}

/// Why a registry refused a request. A refused request changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    Duplicate(OptionId),
    Unknown { id: OptionId, known: Vec<OptionId> },
    RepeatedBackup(OptionId),
    ChosenAsBackup(OptionId),
    NothingChosen,
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(id) => write!(f, "option `{id}` is already plugged in"),
            Self::Unknown { id, known } => {
                write!(f, "unknown option `{id}`; known options: {}", listed(known))
            }
            Self::RepeatedBackup(id) => write!(f, "backup `{id}` is listed twice"),
            Self::ChosenAsBackup(id) => {
                write!(
                    f,
                    "option `{id}` is the chosen one, so it cannot be a backup"
                )
            }
            Self::NothingChosen => f.write_str("no option is chosen"),
        }
    }
}

impl std::error::Error for RegistryError {}

fn listed(ids: &[OptionId]) -> String {
    if ids.is_empty() {
        return "none".to_owned();
    }
    let names: Vec<&str> = ids.iter().map(OptionId::as_str).collect();
    names.join(", ")
}
