//! Where the labels of a figure stand, found in a text recognition of its
//! picture, so that each can be covered. Rather no place than a wrong one.

mod area;
mod bounds;
mod chains;
mod letters;
mod picture;
mod places;
mod seen;

pub use bounds::{
    Drawn, LONGEST_LABEL, MOST_FIGURE_WORDS, MOST_LABELS, MOST_RUNS, Refusal, TooMuch,
};
pub use places::places;
