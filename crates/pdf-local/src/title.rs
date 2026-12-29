use gateway_pdf::LONGEST_TITLE;

use crate::text_string::text_string;

/// A text string of a PDF as a title: words parted by single spaces, cut to
/// the longest a title may be.
pub(crate) fn title(bytes: &[u8]) -> String {
    let space = |letter: char| if letter.is_control() { ' ' } else { letter };
    let spaced: String = text_string(bytes).chars().map(space).collect();
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let cut: String = words.join(" ").chars().take(LONGEST_TITLE).collect();
    cut.trim_end().to_owned()
}
