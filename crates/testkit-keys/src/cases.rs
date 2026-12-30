use gateway_keys::{KeyError, KeyStore, Secret};

/// The only names the cases keep keys under.
pub const FIRST: &str = "made-up-first";
pub const SECOND: &str = "made-up-second";

fn secret(text: &str) -> Secret {
    Secret::new(text).expect("a good key")
}

fn kept(store: &dyn KeyStore, provider: &str) -> Option<String> {
    let found = store.read(provider).expect("the store answers");
    found.map(|key| key.expose().to_owned())
}

fn keep(store: &dyn KeyStore, provider: &str, text: &str) {
    let done = store.keep(provider, &secret(text));
    assert_eq!(done, Ok(()), "a key is kept");
}

pub fn nothing_is_read_before_a_key_is_kept(store: &dyn KeyStore) {
    assert!(kept(store, FIRST).is_none(), "no key is there yet");
}

pub fn a_key_that_was_kept_is_read(store: &dyn KeyStore) {
    keep(store, FIRST, "made-up-key-zebra");
    let read = kept(store, FIRST);
    assert!(read.as_deref() == Some("made-up-key-zebra"), "the kept key");
}

pub fn keeping_again_replaces_the_key(store: &dyn KeyStore) {
    keep(store, FIRST, "made-up-key-zebra");
    keep(store, FIRST, "made-up-key-otter");
    let read = kept(store, FIRST);
    assert!(
        read.as_deref() == Some("made-up-key-otter"),
        "the later key"
    );
}

pub fn providers_do_not_mix(store: &dyn KeyStore) {
    keep(store, FIRST, "made-up-key-zebra");
    assert!(kept(store, SECOND).is_none(), "another has no key");
    keep(store, SECOND, "made-up-key-otter");
    assert_eq!(store.remove(SECOND), Ok(()));
    let read = kept(store, FIRST);
    assert!(read.as_deref() == Some("made-up-key-zebra"), "its own key");
}

pub fn a_removed_key_is_gone(store: &dyn KeyStore) {
    keep(store, FIRST, "made-up-key-zebra");
    assert_eq!(store.remove(FIRST), Ok(()));
    assert!(kept(store, FIRST).is_none(), "the key is gone");
}

pub fn removing_where_no_key_is_kept_is_no_error(store: &dyn KeyStore) {
    assert_eq!(store.remove(FIRST), Ok(()));
    assert_eq!(store.remove(FIRST), Ok(()));
}

pub fn names_that_are_no_provider_are_refused(store: &dyn KeyStore) {
    for name in ["", "Claude", "a b", "a/b", &"a".repeat(33)] {
        let read = store.read(name).err();
        let done = store.keep(name, &secret("made-up-key-zebra")).err();
        let removed = store.remove(name).err();
        let refused = Some(KeyError::BadName);
        assert_eq!([read, done, removed], [refused; 3], "{name:?}");
    }
}
