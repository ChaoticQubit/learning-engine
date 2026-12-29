/// The rule for a name, in the words an error message shows.
pub const NAME_RULE: &str = "1 to 64 small letters, digits and single hyphens between them";

const MAX_LEN: usize = 64;

/// Whether `text` is a name as settings and saved data spell it, for example
/// `hugging-face`. [`NAME_RULE`] says what that takes.
pub fn is_name(text: &str) -> bool {
    text.len() <= MAX_LEN && text.split('-').all(is_word)
}

fn is_word(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}
