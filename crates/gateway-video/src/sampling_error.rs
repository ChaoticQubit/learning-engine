use std::fmt;

/// Why a [`Sampling`](crate::Sampling) was refused when it was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingError {
    Rate { per_second: u32 },
    Side { side: u32 },
}

impl fmt::Display for SamplingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rate { per_second } => {
                write!(f, "{per_second} frames for each second is not 1 to 30")
            }
            Self::Side { side } => {
                write!(f, "longest side {side} is not 16 to 1920 pixels")
            }
        }
    }
}

impl std::error::Error for SamplingError {}
