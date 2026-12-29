/// The bytes of a text string that are looked at.
const MOST_BYTES: usize = 4096;

/// What `PDFDocEncoding` has from 0x18 to 0x1F.
const ACCENTS: &str = "\u{2d8}\u{2c7}\u{2c6}\u{2d9}\u{2dd}\u{2db}\u{2da}\u{2dc}";

/// What `PDFDocEncoding` has from 0x80 to 0xA0.
const SIGNS: &str = "\u{2022}\u{2020}\u{2021}\u{2026}\u{2014}\u{2013}\u{192}\u{2044}\
    \u{2039}\u{203a}\u{2212}\u{2030}\u{201e}\u{201c}\u{201d}\u{2018}\
    \u{2019}\u{201a}\u{2122}\u{fb01}\u{fb02}\u{141}\u{152}\u{160}\
    \u{178}\u{17d}\u{131}\u{142}\u{153}\u{161}\u{17e}\u{fffd}\u{20ac}";

/// The letters of a text string of a PDF. Left out are the language marks
/// between two escapes, and what turns the order of the letters round, which
/// could show another text than the one written.
pub(crate) fn text_string(bytes: &[u8]) -> String {
    match &bytes[..bytes.len().min(MOST_BYTES)] {
        [0xfe, 0xff, rest @ ..] => shown(utf16(rest, u16::from_be_bytes)),
        [0xff, 0xfe, rest @ ..] => shown(utf16(rest, u16::from_le_bytes)),
        [0xef, 0xbb, 0xbf, rest @ ..] => shown(String::from_utf8_lossy(rest).chars()),
        plain => shown(plain.iter().map(|&byte| doc_letter(byte))),
    }
}

fn utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> impl Iterator<Item = char> {
    let (pairs, _odd) = bytes.as_chunks::<2>();
    let units = pairs.iter().map(move |&pair| unit(pair));
    char::decode_utf16(units).map(|letter| letter.unwrap_or(char::REPLACEMENT_CHARACTER))
}

fn doc_letter(byte: u8) -> char {
    let from = |table: &str, first: u8| table.chars().nth(usize::from(byte - first));
    let letter = match byte {
        0x18..=0x1f => from(ACCENTS, 0x18),
        0x80..=0xa0 => from(SIGNS, 0x80),
        0x7f | 0xad => None,
        _ => Some(char::from(byte)),
    };
    letter.unwrap_or(char::REPLACEMENT_CHARACTER)
}

fn shown(letters: impl Iterator<Item = char>) -> String {
    let mut language = false;
    let kept = letters.filter(|&letter| {
        let mark = letter == '\u{1b}';
        language ^= mark;
        let turns =
            matches!(letter, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
        !mark && !language && !turns
    });
    kept.collect()
}
