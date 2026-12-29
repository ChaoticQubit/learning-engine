use contract::KEY_ADDRESS;

/// The key in the part of the address after `#`, when it holds one.
pub fn key_in(hash: &str) -> Option<&str> {
    let key = hash.strip_prefix(KEY_ADDRESS)?;
    let whole = !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_alphanumeric());
    whole.then_some(key)
}
