use contract::{Id, Label, Scope, Topic};
use uuid::Uuid;

/// The id that stands for `number`.
pub fn id<T>(number: u128) -> Id<T> {
    Id::from_uuid(Uuid::from_u128(number))
}

/// The label of this name. Panics on a name that is no label.
#[must_use]
pub fn label(name: &str) -> Label {
    Label::new(name).expect("a fair label")
}

/// One learner of one tenant, each known by a number.
#[must_use]
pub fn scope(tenant: u128, learner: u128) -> Scope {
    Scope {
        tenant: id(tenant),
        learner: id(learner),
    }
}

/// The learner of the samples.
#[must_use]
pub fn mine() -> Scope {
    scope(1, 1)
}

/// The topic of this kind that `number` stands for.
#[must_use]
pub fn topic(kind: &str, number: u128) -> Topic {
    Topic {
        kind: label(kind),
        id: Uuid::from_u128(number),
    }
}
