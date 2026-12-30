use unicode_normalization::char::decompose_canonical;

/// The word without capitals and without the accents of Latin letters.
pub(crate) fn folded(word: &str) -> String {
    let small = word.to_lowercase();
    let kept = small
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c));
    kept.map(plain).collect()
}

/// The Latin letter below the accents of `letter`. Letters of other scripts stay
/// whole.
fn plain(letter: char) -> char {
    let mut first = None;
    decompose_canonical(letter, |part| {
        first.get_or_insert(part);
    });
    first.filter(char::is_ascii_alphabetic).unwrap_or(letter)
}
