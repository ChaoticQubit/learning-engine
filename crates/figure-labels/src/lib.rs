//! Where the labels of a figure stand, found in a text recognition of its
//! picture, so that each can be covered. Rather no place than a wrong one.

mod agreed;
mod area;
mod bounds;
mod chains;
mod letters;
mod picture;
mod place;
mod places;
mod seen;
mod shown;

pub use agreed::agreed;
pub use bounds::{
    Drawn, LONGEST_LABEL, MOST_FIGURE_WORDS, MOST_LABELS, MOST_RUNS, Refusal, TooMuch,
};
pub use place::Place;
pub use places::places;
pub use shown::still_read;
