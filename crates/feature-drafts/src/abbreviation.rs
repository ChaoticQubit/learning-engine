use crate::words::plain;

const SHORTEST: usize = 2;
const LONGEST: usize = 8;

/// Whether `word` is an abbreviation: one word of capitals and digits, with at
/// least two capitals. A plural ending does not count.
pub(crate) fn is_abbreviation(word: &str) -> bool {
    let stem = word.strip_suffix('s').unwrap_or(word);
    let letters = stem.chars().count();
    let signs = |sign: char| sign.is_uppercase() || sign.is_ascii_digit() || sign == '-';
    let capitals = stem.chars().filter(|sign| sign.is_uppercase()).count();
    (SHORTEST..=LONGEST).contains(&letters) && capitals >= SHORTEST && stem.chars().all(signs)
}

/// Whether words of `text` in a row begin with the letters of `abbreviation`.
pub(crate) fn spells_out(text: &str, abbreviation: &str) -> bool {
    let stem = abbreviation.strip_suffix('s').unwrap_or(abbreviation);
    let wanted = plain(stem).replace(' ', "");
    let initials: String = plain(text)
        .split(' ')
        .filter_map(|word| word.chars().next())
        .collect();
    initials.contains(&wanted)
}

/// The abbreviation that `passage` writes in brackets right after `answer`.
pub(crate) fn short_form(passage: &str, answer: &str) -> Option<String> {
    let passage = passage.split_whitespace().collect::<Vec<_>>().join(" ");
    let lowered = passage.to_lowercase();
    let lead = format!("{} (", answer.to_lowercase());
    let at = lowered.find(&lead)? + lead.len();
    let inside = passage.get(at..)?.split_once(')')?.0;
    is_abbreviation(inside).then(|| inside.to_owned())
}
