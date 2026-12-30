mod access;
mod books;
mod drafts;
mod error;
mod guard;
mod input;
mod lines;
mod mark_questions;
mod marks;
mod pages;
mod patient_body;
mod patient_stream;
mod questions;
mod router;
mod screens;
mod serve;
mod silence;
mod study;
mod videos;

pub use access::{Access, Refused};
pub use axum::Router;
/// What [`Access`] looks at.
pub use axum::http::request::Parts as RequestParts;
pub use router::{router, site};
pub use serve::serve;
