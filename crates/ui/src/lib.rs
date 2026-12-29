mod backend;
mod error;
#[cfg(target_arch = "wasm32")]
mod http;
mod response;
mod routes;

pub use backend::Backend;
pub use error::BackendError;
#[cfg(target_arch = "wasm32")]
pub use http::HttpBackend;
pub use response::{check, parse};
pub use routes::{
    accept, answers, book, books, judgements, new_question, page, picture, questions, quote,
    reject, replace, study_cards,
};
