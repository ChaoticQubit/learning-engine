mod clean;
mod closeness;
mod edits;
mod phrase;
mod skeleton;
mod spelled;
mod standing;
mod word;
mod written;

pub use closeness::Closeness;
pub use phrase::Phrase;
pub use spelled::{Spelled, spelled};
pub use standing::stands_in;
pub use written::{composed, one_line};
