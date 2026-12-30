use crate::words::plain;

const SHORTEST: usize = 2;
const LONGEST: usize = 8;

/// Whether `word` is an abbreviation: one word of capitals and digits, with at
/// least two capitals. A plural ending does not count.
pub(crate) fn is_abbreviation(word: &str) -> bool {
    let stem = stem(word);
    let letters = stem.chars().count();
    let signs = |sign: char| sign.is_uppercase() || sign.is_ascii_digit() || sign == '-';
    let capitals = stem.chars().filter(|sign| sign.is_uppercase()).count();
    (SHORTEST..=LONGEST).contains(&letters) && capitals >= SHORTEST && stem.chars().all(signs)
}

/// Whether words of `text` in a row begin with the letters of `abbreviation`.
pub(crate) fn spells_out(text: &str, abbreviation: &str) -> bool {
    let wanted = plain(stem(abbreviation)).replace(' ', "");
    initials(plain(text).split(' ')).contains(&wanted)
}

/// The abbreviation that `passage` writes in brackets right after `answer`,
/// when it stands for the whole of the answer and not for a longer term.
pub(crate) fn short_form(passage: &str, answer: &str) -> Option<String> {
    let answer = plain(answer);
    let pieces: Vec<&str> = passage.split('(').collect();
    let mut brackets = pieces.windows(2).filter_map(|pair| {
        let [before, after] = pair else { return None };
        Some((plain(before), after.split_once(')')?.0.trim()))
    });
    let (_, short) = brackets
        .find(|(before, short)| is_abbreviation(short) && stands_for(short, before, &answer))?;
    Some(short.to_owned())
}

/// Whether `short`, written after the words `before`, is short for `answer`,
/// the last of them. Where the first letters of as many words spell it, it is
/// short for exactly these. Else its letters stand in the answer in order.
fn stands_for(short: &str, before: &str, answer: &str) -> bool {
    let Some(sooner) = before.strip_suffix(answer) else {
        return false;
    };
    if !(sooner.is_empty() || sooner.ends_with(' ')) {
        return false;
    }
    let letters = plain(stem(short));
    let letters: Vec<char> = letters
        .chars()
        .filter(|sign| sign.is_alphabetic())
        .collect();
    let words: Vec<&str> = before.split(' ').collect();
    let spelled = &words[words.len().saturating_sub(letters.len())..];
    if initials(spelled.iter().copied())
        .chars()
        .eq(letters.iter().copied())
    {
        return spelled.join(" ") == answer;
    }
    let mut rest = answer.chars();
    let first = answer.chars().next();
    first == letters.first().copied() && letters.iter().all(|letter| rest.any(|one| one == *letter))
}

/// An abbreviation without the ending of its plural.
fn stem(abbreviation: &str) -> &str {
    abbreviation.strip_suffix('s').unwrap_or(abbreviation)
}

fn initials<'a>(words: impl Iterator<Item = &'a str>) -> String {
    words.filter_map(|word| word.chars().next()).collect()
}
