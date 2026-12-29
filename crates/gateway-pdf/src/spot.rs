use crate::ValueError;

/// Where on a page something starts, as fractions of the page as it is shown.
/// A file may name only one of the two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    across: Option<f64>,
    down: Option<f64>,
}

impl Eq for Spot {}

impl Spot {
    /// At least one of the two is there, and each lies from 0 to 1.
    pub fn new(across: Option<f64>, down: Option<f64>) -> Result<Self, ValueError> {
        if across.is_none() && down.is_none() {
            return Err(ValueError::EmptySpot);
        }
        let mut named = across.into_iter().chain(down);
        if !named.all(|part| (0.0..=1.0).contains(&part)) {
            return Err(ValueError::SpotOutsidePage);
        }
        Ok(Self { across, down })
    }

    pub fn across(&self) -> Option<f64> {
        self.across
    }

    pub fn down(&self) -> Option<f64> {
        self.down
    }
}
