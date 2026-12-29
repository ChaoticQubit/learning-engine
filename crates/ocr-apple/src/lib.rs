#[cfg(not(any(target_os = "macos", target_os = "ios")))]
mod absent;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple;

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
pub use absent::AppleReader;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub use apple::AppleReader;
