use contract::Id;
use uuid::Uuid;

/// A random id. Make one for each intent and keep it while trying again.
pub fn new_id<T>() -> Id<T> {
    Id::from_uuid(Uuid::new_v4())
}
