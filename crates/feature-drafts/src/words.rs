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
