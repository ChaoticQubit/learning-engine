pub(crate) mod backend;
pub(crate) mod file;
pub(crate) mod gave_nothing;
#[cfg(target_arch = "wasm32")]
mod http;
pub(crate) mod look;
#[cfg(target_arch = "wasm32")]
pub(crate) mod pause;
pub(crate) mod routes;
pub(crate) mod sending;
pub(crate) mod sentence;
pub(crate) mod sureness;
pub(crate) mod told;
#[cfg(target_arch = "wasm32")]
pub(crate) mod upload;
pub(crate) mod way;
pub(crate) mod written;
