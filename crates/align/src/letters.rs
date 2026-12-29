use text::spelled;

/// The letters of a text one after the other, so that spaces, line breaks and
/// words split or joined make no difference.
pub(crate) fn letters(text: &str) -> Vec<char> {
    let words = spelled(text).into_iter();
    words
        .flat_map(|word| word.letters.chars().collect::<Vec<_>>())
        .collect()
}
