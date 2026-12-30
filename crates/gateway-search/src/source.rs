use contract::{Label, Topic};

/// Where pieces come from: those of `kind` that are about `about`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub kind: Label,
    pub about: Topic,
}

/// A source whose pieces are all in the index, cut the way `version` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filled {
    pub source: Source,
    pub version: u32,
}
