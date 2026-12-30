mod books;
mod clock;
mod drafts;
mod engine;
mod error;
mod fallback;
mod judging;
mod lines;
mod ollama;
mod png;
mod questions;
mod shelf;
mod study;
mod turns;
mod warming;
mod writing;

pub use books::Books;
pub use clock::Clock;
pub use drafts::Drafts;
pub use engine::{Engine, Parts};
pub use error::EngineError;
/// The most bytes the file of a book may have.
pub use feature_library::LARGEST_FILE as LARGEST_BOOK;
/// What a model given to [`Engine::with_model`] is made of.
pub use gateway_model::{Completion, Model, ModelError, Prompt, Usage};
/// The reader of this machine, and the two sides of one that reads in a process
/// of its own. A program that can start one gives it to [`Engine::open_with`].
pub use pdf_local::LocalPdf;
pub use pdf_process::{Limits as PdfLimits, ProcessPdf, serve as serve_pdf};
pub use questions::Questions;
pub use study::Study;
pub use writing::Writing;
