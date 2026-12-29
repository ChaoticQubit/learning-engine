#[cfg(not(any(target_os = "macos", target_os = "ios")))]
mod absent;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod font;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod page;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod reading;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod refusals;
