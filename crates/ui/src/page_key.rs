use crate::selection::Step;

/// What a key asks for on the words of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageKey {
    Word(Step),
    Back,
    Forward,
    Clear,
    /// Make a question of the chosen words.
    Take,
}

/// What the key the browser names `key` means there.
pub fn page_key(key: &str, shift: bool) -> Option<PageKey> {
    let step = match (key, shift) {
        ("ArrowRight", false) => Step::Next,
        ("ArrowLeft", false) => Step::Previous,
        ("ArrowRight", true) => Step::Longer,
        ("ArrowLeft", true) => Step::Shorter,
        ("PageUp", _) => return Some(PageKey::Back),
        ("PageDown", _) => return Some(PageKey::Forward),
        ("Escape", _) => return Some(PageKey::Clear),
        ("Enter", _) => return Some(PageKey::Take),
        _ => return None,
    };
    Some(PageKey::Word(step))
}
