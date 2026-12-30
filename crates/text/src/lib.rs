mod clean;
mod closeness;
mod edits;
mod phrase;
mod sentences;
mod skeleton;
mod spelled;
mod standing;
mod word;
mod written;

pub use closeness::Closeness;
pub use phrase::Phrase;
pub use sentences::{sentences, word_spans};
pub use spelled::{Spelled, spelled};
pub use standing::stands_in;
pub use written::{composed, one_line};
