/// What a caption names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Figure,
    Table,
}

const FIGURES: [&str; 7] = [
    "figure",
    "fig",
    "figura",
    "abbildung",
    "abb",
    "exhibit",
    "diagram",
];
const TABLES: [&str; 6] = ["table", "tabla", "tableau", "tabelle", "tabella", "tabela"];
const DASHES: [char; 2] = ['\u{2013}', '\u{2011}'];
const LONGEST_NUMBER: usize = 9;

/// The beginning of a line that reads like a caption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub kind: Kind,
    pub label: String,
    /// A point, colon or dash stands after the number.
    pub closed: bool,
    pub rest: String,
}

pub(crate) fn kind_of(word: &str) -> Option<Kind> {
    let word = word.trim_end_matches('.').to_lowercase();
    let is = |names: &[&str]| names.contains(&word.as_str());
    if is(&FIGURES) {
        Some(Kind::Figure)
    } else {
        is(&TABLES).then_some(Kind::Table)
    }
}

/// The length in bytes of the number these letters begin with: `1`, `1-1`,
/// `2.4`, `B-1`, `6A`, `III`. `None` without a digit unless all is Roman, and
/// past nine characters.
pub fn number_end(letters: impl Iterator<Item = char>) -> Option<usize> {
    let mut letters = letters.peekable();
    let (mut end, mut length, mut capitals) = (0, 0, 0);
    let (mut digits, mut roman) = (false, true);
    while let Some(letter) = letters.next() {
        let next = letters.peek().copied();
        let fits = match letter {
            '0'..='9' => {
                digits = true;
                true
            }
            'A'..='Z' => {
                capitals += 1;
                capitals <= 2 || roman
            }
            'a'..='h' => digits && next.is_none_or(|next| !next.is_alphanumeric()),
            _ => end > 0 && joins(letter, next),
        };
        if !fits {
            break;
        }
        length += 1;
        if length > LONGEST_NUMBER {
            return None;
        }
        roman &= is_roman(letter);
        end += letter.len_utf8();
    }
    ((digits || roman) && end > 0).then_some(end)
}

/// The number a word begins with, and what stands behind it in the word.
pub(crate) fn number_of(word: &str) -> Option<(String, &str)> {
    let (number, behind) = word.split_at_checked(number_end(word.chars())?)?;
    Some((number.replace(DASHES, "-"), behind))
}

fn joins(sign: char, next: Option<char>) -> bool {
    let joining = sign == '-' || sign == '.' || DASHES.contains(&sign);
    let part = |next: char| next.is_ascii_digit() || (sign == '-' && next.is_ascii_uppercase());
    joining && next.is_some_and(part)
}

fn is_roman(letter: char) -> bool {
    matches!(letter, 'I' | 'V' | 'X' | 'L')
}

/// `None` unless the line starts with a word for figure or table and a number,
/// and what follows reads like a caption rather than a sentence.
pub fn start(text: &str) -> Option<Start> {
    let mut words = text.split(' ').filter(|word| !word.is_empty());
    let kind = kind_of(words.next()?)?;
    let (label, behind) = number_of(words.next()?)?;
    let rest = words.collect::<Vec<_>>().join(" ");
    let next = behind.chars().next().or_else(|| rest.chars().next());
    let closed = match behind.chars().next() {
        Some(sign) => ".:|\u{2014}\u{2013}-".contains(sign),
        None => rest.starts_with(['|', ':', '\u{2014}', '\u{2013}', '-']),
    };
    if !closed && next.is_some_and(|next| !next.is_uppercase()) {
        return None;
    }
    let rest = format!("{behind} {rest}").trim().to_owned();
    Some(Start {
        kind,
        label,
        closed,
        rest,
    })
}
