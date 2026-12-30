pub(super) const WIDTH: u32 = 900;
pub(super) const HEIGHT: u32 = 560;
pub(super) const LINES: u32 = 9;
pub(super) const WORDS: u32 = 7;
/// The width of one drawn letter with the space after it.
pub(super) const ADVANCE: u32 = 11;
pub(super) const LETTER: u32 = 14;
pub(super) const LEFT: u32 = 100;

pub(super) fn mixed(seed: u32) -> u32 {
    let spread = seed.wrapping_mul(0x9E37_79B1);
    (spread ^ (spread >> 15)).wrapping_mul(0x85EB_CA6B) >> 7
}

/// The letters of one word of a drawn page, all different from page to page.
pub(super) fn word(page: u32, line: u32, word: u32) -> String {
    let seed = mixed(page * 1009 + line * 31 + word);
    let letters = 3 + seed % 5;
    let letter = |at: u32| char::from(b'a' + (mixed(seed + at * 7919) % 26) as u8);
    (0..letters).map(letter).collect()
}

/// The first and the last column of a word.
pub(super) fn columns(page: u32, line: u32, number: u32) -> (u32, u32) {
    let wide = |at| word(page, line, at).len() as u32 * ADVANCE;
    let left = LEFT + (0..number).map(|before| wide(before) + 8).sum::<u32>();
    (left, left + wide(number) - 3)
}

pub(super) const fn baseline(line: u32) -> u32 {
    80 + line * 48
}

/// The text of a page of the drawn book, its lines parted by `\n`.
pub fn drawn_text(page: u32) -> String {
    let line = |line| {
        let words = (0..WORDS).map(|at| word(page, line, at));
        words.collect::<Vec<_>>().join(" ")
    };
    (0..LINES).map(line).collect::<Vec<_>>().join("\n")
}
