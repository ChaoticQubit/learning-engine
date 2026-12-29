mod check;
mod names;
mod problem;
mod size;
mod source;
mod syntax;

pub(crate) use check::check;
pub use names::{refused_crate_name, refused_names};
pub use problem::{Problem, Severity};
pub use size::{crate_length, file_length, test_length};
pub use source::SourceFile;
pub use syntax::{allow_attribute, facade, inline_tests, own_wildcard};
