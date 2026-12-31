use gateway_pdf::MOST_LETTER_CHARS;
use hayro::hayro_interpret::font::Glyph;
use hayro::hayro_interpret::hayro_cmap::BfString;

/// The text of a letter, with joined letters written out. A single space stands
/// for white space. Empty for a letter that cannot be read: it still holds its
/// place, so the word around it is not parted there. No more than
/// [`MOST_LETTER_CHARS`] characters.
pub(crate) fn letter_text(glyph: &Glyph<'_>) -> String {
    let mapped = glyph.as_unicode().map(|answer| match answer {
        BfString::Char(letter) => letter.to_string(),
        BfString::String(letters) => letters,
    });
    let text = match glyph {
        Glyph::Type3(_) if mapped.as_deref().is_none_or(is_no_answer) => {
            printable(glyph.char_code())
        }
        _ => mapped,
    };
    let text = text.unwrap_or_default();
    if !text.is_empty() && text.chars().all(char::is_whitespace) {
        return " ".to_owned();
    }
    let written = text.chars().flat_map(written_out);
    written.take(MOST_LETTER_CHARS).collect()
}

/// The parts of joined letters, or the letter itself if it can be read.
fn written_out(letter: char) -> impl Iterator<Item = char> {
    let parts = joined(letter);
    let alone = (parts.is_none() && is_readable(letter)).then_some(letter);
    parts.unwrap_or_default().chars().chain(alone)
}

fn is_no_answer(text: &str) -> bool {
    text.starts_with(['\0', '\u{fffd}'])
}

/// The character of a code that is printable ASCII.
fn printable(code: u32) -> Option<String> {
    let letter = char::from_u32(code)?;
    (letter == ' ' || letter.is_ascii_graphic()).then(|| letter.to_string())
}

fn is_readable(letter: char) -> bool {
    !letter.is_control() && !letter.is_whitespace() && letter != '\u{fffd}'
}

fn joined(letter: char) -> Option<&'static str> {
    Some(match letter {
        '\u{fb00}' => "ff",
        '\u{fb01}' => "fi",
        '\u{fb02}' => "fl",
        '\u{fb03}' => "ffi",
        '\u{fb04}' => "ffl",
        '\u{fb05}' | '\u{fb06}' => "st",
        _ => return None,
    })
}
