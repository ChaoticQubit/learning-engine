/// Where the learner is. It is kept after the `#` of the address, so that a
/// reload and the back button work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Today,
    Books,
}

impl Place {
    pub fn parse(address: &str) -> Self {
        match address.strip_prefix("#/") {
            Some("books") => Self::Books,
            _ => Self::Today,
        }
    }

    pub fn address(self) -> String {
        match self {
            Self::Today => "#/".to_owned(),
            Self::Books => "#/books".to_owned(),
        }
    }
}
