use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The letters and digits of words, without accents, signs, spaces or the last
/// zeros of a decimal. Two texts that share it are near, never the same.
pub(crate) fn skeleton<'a>(words: impl Iterator<Item = &'a str>) -> String {
    let mut bones = String::new();
    for word in words {
        let (whole, decimals) = without_last_zeros(word);
        let letters = whole.nfd().chain(decimals.nfd());
        let kept = letters.filter(|&c| c.is_alphanumeric() && !is_combining_mark(c));
        kept.for_each(|letter| match spelled_out(letter) {
            Some(spelling) => bones.push_str(spelling),
            None => bones.push(letter),
        });
    }
    bones
}

fn without_last_zeros(word: &str) -> (&str, &str) {
    match word.split_once('.') {
        Some((whole, decimals)) if decimals.bytes().all(|byte| byte.is_ascii_digit()) => {
            (whole, decimals.trim_end_matches('0'))
        }
        _ => (word, ""),
    }
}

/// How a letter that carries no accent mark is typed on an English keyboard.
pub(crate) fn spelled_out(letter: char) -> Option<&'static str> {
    Some(match letter {
        '\u{df}' => "ss",
        '\u{e6}' => "ae",
        '\u{153}' => "oe",
        '\u{f8}' => "o",
        '\u{142}' => "l",
        '\u{111}' | '\u{f0}' => "d",
        '\u{127}' => "h",
        '\u{167}' => "t",
        '\u{131}' => "i",
        '\u{3c2}' => "\u{3c3}",
        _ => return None,
    })
}
