/// The words of a text in small letters, one space between them.
pub(crate) fn plain(text: &str) -> String {
    let lowered = text.to_lowercase();
    let words = lowered.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

/// Whether the words of `part` stand in `whole` as they are and in a row.
pub(crate) fn within(whole: &str, part: &str) -> bool {
    let (whole, part) = (plain(whole), plain(part));
    format!(" {whole} ").contains(&format!(" {part} "))
}

/// Whether two options say the same, or one says a part of the other. Where a
/// sign matters, as in `-4` or `x + 1`, only equal ones do.
pub(crate) fn overlap(one: &str, other: &str) -> bool {
    if has_sign(one) || has_sign(other) {
        return exact(one) == exact(other);
    }
    within(one, other) || within(other, one)
}

/// The text in small letters without spaces and without a full stop.
pub(crate) fn exact(text: &str) -> String {
    let lowered = text.trim().trim_end_matches('.').to_lowercase();
    lowered.split_whitespace().collect()
}

/// Whether the text holds a sign that is more than punctuation.
pub(crate) fn has_sign(text: &str) -> bool {
    let letters: Vec<char> = text.chars().collect();
    let beside = |at: usize, fits: fn(char) -> bool| {
        let before = at.checked_sub(1).and_then(|at| letters.get(at));
        let after = letters.get(at + 1);
        before.is_some_and(|&letter| fits(letter)) && after.is_some_and(|&letter| fits(letter))
    };
    letters
        .iter()
        .enumerate()
        .any(|(at, &letter)| match letter {
            '.' | ',' => beside(at, |near| near.is_ascii_digit()),
            '-' | '/' => !beside(at, char::is_alphabetic),
            ';' | ':' | '!' | '?' | '(' | ')' | '"' | '\'' | '\u{2018}'..='\u{201F}' => false,
            other => !(other.is_alphanumeric() || other.is_whitespace()),
        })
}
