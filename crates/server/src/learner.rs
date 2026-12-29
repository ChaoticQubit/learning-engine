use api::{Access, Refused, RequestParts};
use contract::{KEY_HEADER, KEY_SCHEME, LearnerId, Scope, TenantId};
use uuid::Uuid;

use crate::key::Key;

/// The one learner of this machine, known by the key of this start. The ids
/// never change, so the data of yesterday is found today.
pub(crate) struct Learner(pub(crate) Key);

impl Access for Learner {
    fn scope(&self, request: &RequestParts) -> Result<Scope, Refused> {
        let said = request.headers.get(KEY_HEADER).ok_or(Refused)?;
        let said = said.as_bytes().strip_prefix(KEY_SCHEME.as_bytes());
        if !said.is_some_and(|said| self.0.is(said)) {
            return Err(Refused);
        }
        Ok(Scope {
            tenant: TenantId::from_uuid(Uuid::from_u128(1)),
            learner: LearnerId::from_uuid(Uuid::from_u128(1)),
        })
    }
}
