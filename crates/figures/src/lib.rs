//! The figures and tables of a book, found from the letters and marks of its
//! pages.

mod area;
mod blocks;
mod captions;
mod islands;
mod limits;
mod lines;
mod listed;
pub mod parts;
mod rows;
mod rules;
mod text;
mod words;
mod work;

pub use limits::{
    LEAST_SIDE, MOST_AROUND_LETTERS, MOST_CAPTION_LETTERS, MOST_CAPTIONS, MOST_FIGURES,
    MOST_HELD_LETTERS, MOST_LOOSE, MOST_MENTIONS, MOST_NAMED, MOST_SENTENCE_LETTERS,
};
pub use words::Kind;
