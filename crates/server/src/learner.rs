use api::{Access, Refused, RequestParts};
use contract::{LearnerId, Scope, TenantId};
use uuid::Uuid;

/// The one learner of this machine. The ids never change, so the data of
/// yesterday is found today.
pub(crate) struct Learner;

impl Access for Learner {
    fn scope(&self, _: &RequestParts) -> Result<Scope, Refused> {
        Ok(Scope {
            tenant: TenantId::from_uuid(Uuid::from_u128(1)),
            learner: LearnerId::from_uuid(Uuid::from_u128(1)),
        })
    }
}
