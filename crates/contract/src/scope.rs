use serde::{Deserialize, Serialize};

use crate::id::{LearnerId, TenantId};

/// Whose data a value belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Scope {
    pub tenant: TenantId,
    pub learner: LearnerId,
}
