//! The steps of the finder, each open to be tried on a page made by hand.

pub use crate::alone::{Candidate, candidates};
pub use crate::area::Area;
pub use crate::blocks::{Block, blocks};
pub use crate::captions::{Caption, captions};
pub use crate::islands::islands;
pub use crate::lines::{Line, lines};
pub use crate::rules::{tables, without_underlines};
pub use crate::sentences::{Named, named};
pub use crate::words::{Kind, Start, number_end, start};
pub use crate::work::{MOST_WORK, Work};
