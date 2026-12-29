use std::fmt::Debug;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Panics unless `value` is written as exactly `json` and `json` reads back
/// as `value`.
pub fn pinned<T>(value: T, json: &str)
where
    T: Serialize + DeserializeOwned + PartialEq + Debug,
{
    assert_eq!(serde_json::to_string(&value).expect("serializes"), json);
    assert_eq!(serde_json::from_str::<T>(json).expect("parses"), value);
}

/// The message that refuses `json` as a `T`. Panics when it is accepted.
pub fn refusal<T: DeserializeOwned + Debug>(json: &str) -> String {
    serde_json::from_str::<T>(json)
        .expect_err("must be refused")
        .to_string()
}

/// What `json` reads as. Panics when it is refused.
pub fn read<T: DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).expect("parses")
}
