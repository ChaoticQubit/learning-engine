//! The figures and tables of a book, found from the letters and marks of its
//! pages.

mod alone;
mod area;
mod band;
mod blocks;
mod book;
mod captions;
mod choose;
mod finder;
mod found;
mod gathered;
mod grow;
mod islands;
mod layout;
mod limits;
mod lines;
mod listed;
mod loose;
pub mod parts;
mod reading;
mod rows;
mod rules;
mod running;
mod scan;
mod sentences;
mod sheet;
mod survey;
mod text;
mod turn;
mod views;
mod words;
mod work;

pub use finder::{FINDER_VERSION, Finder};
pub use found::{Figure, Found, Loose, Mention};
pub use limits::{
    LEAST_SIDE, MOST_AROUND_LETTERS, MOST_CAPTION_LETTERS, MOST_CAPTIONS, MOST_FIGURES,
    MOST_HELD_LETTERS, MOST_LOOSE, MOST_MENTIONS, MOST_NAMED, MOST_SENTENCE_LETTERS,
};
pub use survey::Survey;
pub use words::Kind;
