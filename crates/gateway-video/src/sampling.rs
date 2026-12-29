use std::ops::RangeInclusive;

use contract::LongestSide;

use crate::SamplingError;

const PER_SECOND: RangeInclusive<u32> = 1..=30;
const SIDE: RangeInclusive<u32> = 16..=1920;

/// Which frames of a video are wanted: so many for each second, 1 to 30, with a
/// longest side of 16 to 1920 pixels. A smaller video is not made larger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sampling {
    per_second: u32,
    longest_side: LongestSide,
}

impl Sampling {
    pub fn new(per_second: u32, longest_side: LongestSide) -> Result<Self, SamplingError> {
        if !PER_SECOND.contains(&per_second) {
            return Err(SamplingError::Rate { per_second });
        }
        let side = longest_side.get();
        if !SIDE.contains(&side) {
            return Err(SamplingError::Side { side });
        }
        Ok(Self {
            per_second,
            longest_side,
        })
    }

    pub const fn per_second(self) -> u32 {
        self.per_second
    }

    pub const fn longest_side(self) -> LongestSide {
        self.longest_side
    }
}
