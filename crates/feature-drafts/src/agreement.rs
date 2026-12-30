use text::one_line;

use crate::words::{exact, has_sign};

/// Words that may stand before the key.
const OPENERS: &str = "it is are they that this these the a an its their via";

/// Words that may open what stands after the key.
const JOINERS: &str = "of in";

/// Words that deny, set against or turn round what stands beside them.
const TURNING: &str = "not no never neither nor without except none nobody nothing cannot non
    unlike instead rather but than or and from to minus negative versus against";

const NUMBERS: &str = "zero one two three four five six seven eight nine ten eleven twelve
    thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty thirty forty fifty
    sixty seventy eighty ninety hundred thousand million billion dozen percent";

/// Words that only an English question is likely to hold.
const ENGLISH: &str = "the what which does are where when how who why";

const EDGES: [char; 15] = [
    '.', ',', ';', ':', '!', '?', '"', '\'', '(', ')', '[', ']', '\u{201c}', '\u{201d}', '\u{2018}',
];

/// Whether `theirs`, the answer given to `question` without the key, says one
/// of the accepted answers: the same text, or with a few harmless words around
/// it. Where a sign matters, as in `-4` or `x + y`, only an equal one does.
pub(crate) fn agrees(question: &str, accepted: &[String], theirs: &str) -> bool {
    accepted.iter().any(|key| {
        if has_sign(key) || has_sign(theirs) {
            return exact(key) == exact(theirs);
        }
        says(question, &words(key), &words(theirs))
    })
}

fn says(question: &str, key: &[String], reply: &[String]) -> bool {
    if key.is_empty() || key.len() > reply.len() {
        return false;
    }
    let mut runs = reply.windows(key.len()).enumerate();
    runs.any(|(at, run)| {
        let here = key.iter().zip(run).all(|(key, said)| same(key, said));
        here && harmless(question, key, &reply[..at], &reply[at + key.len()..])
    })
}

/// Whether the words around the key leave what it says as it is. Of a question
/// in another language than English no word is known, so none may be there.
fn harmless(question: &str, key: &[String], before: &[String], after: &[String]) -> bool {
    if before.is_empty() && after.is_empty() {
        return true;
    }
    let asked = words(question);
    let english = asked.iter().any(|word| among(ENGLISH, word));
    let more_of_a_number = !after.is_empty() && key.last().is_some_and(|word| is_number(word));
    let turns = before.iter().chain(after).any(|word| turns(word));
    if !english || more_of_a_number || turns {
        return false;
    }
    let opens = before.iter().all(|word| among(OPENERS, word));
    let joined = after.first().is_none_or(|word| among(JOINERS, word));
    let known = |word: &String| {
        among(OPENERS, word) || among(JOINERS, word) || asked.iter().any(|one| same(one, word))
    };
    opens && joined && after.iter().all(known)
}

/// The words of a text as written, without the punctuation around them. A
/// hyphen between two words is as good as a space.
fn words(text: &str) -> Vec<String> {
    let line = one_line(text).replace('\u{2019}', "'");
    let parts = line.split([' ', '-', '\u{2010}']);
    let words = parts.map(|word| word.trim_matches(EDGES));
    let words = words.filter(|word| !word.is_empty());
    words.map(str::to_owned).collect()
}

/// Case is free, except in a word of one or two letters that is no common one:
/// `Co` is cobalt and `CO` is not.
fn same(one: &str, other: &str) -> bool {
    let free = one.chars().count() > 2
        || among(OPENERS, one)
        || among(JOINERS, one)
        || one.eq_ignore_ascii_case("to");
    one == other || (free && one.to_lowercase() == other.to_lowercase())
}

fn among(list: &str, word: &str) -> bool {
    let word = word.to_lowercase();
    list.split_whitespace().any(|one| one == word)
}

fn turns(word: &str) -> bool {
    let number = is_number(word);
    number || among(TURNING, word) || word.to_lowercase().ends_with("n't")
}

fn is_number(word: &str) -> bool {
    word.chars().any(char::is_numeric) || among(NUMBERS, word)
}
