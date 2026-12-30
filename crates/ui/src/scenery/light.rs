/// How the lamp of a stop burns: low until its question is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Low,
    Lit,
    Out,
}

impl Light {
    /// The name the style sheet lights the lamp by.
    pub fn class(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Lit => "lit",
            Self::Out => "out",
        }
    }
}
