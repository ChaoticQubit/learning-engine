use crate::InvalidName;

pub(crate) const NAME_RULE: &str = "1 to 64 small letters, digits and single hyphens between them";

const MAX_LEN: usize = 64;

/// The owned copy of `text` when it is a name as settings and saved data
/// spell it, for example `hugging-face`. That takes 1 to 64 small letters,
/// digits and single hyphens between them.
pub fn checked_name(text: &str) -> Result<String, InvalidName> {
    if text.len() <= MAX_LEN && text.split('-').all(is_word) {
        Ok(text.to_owned())
    } else {
        Err(InvalidName {
            text: text.to_owned(),
        })
    }
}

fn is_word(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}
