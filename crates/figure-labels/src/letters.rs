use crate::LONGEST_LABEL;

/// What two writings of a label share: its letters and digits in small letters,
/// the signs that change what it says, and the points and commas within
/// numbers. Case, spaces, hyphens and line breaks fall away, but not the minus
/// of a number.
pub(crate) fn letters(text: &str) -> String {
    let mut kept = String::new();
    let mut rest = text.chars().peekable();
    let mut before = None;
    while let Some(sign) = rest.next() {
        let opens = !before.replace(sign).is_some_and(char::is_alphanumeric);
        let number_follows = rest.peek().is_some_and(|next| next.is_numeric());
        if opens && number_follows && matches!(sign, '-' | '\u{2212}' | '\u{2013}') {
            kept.push('-');
        }
        let within_a_number = matches!(sign, '.' | ',')
            && kept.ends_with(|before: char| before.is_numeric())
            && number_follows;
        if sign.is_alphanumeric() || matches!(sign, '+' | '#' | '&' | '%') || within_a_number {
            kept.extend(sign.to_lowercase());
        }
    }
    kept
}

/// Whether one letter replaced, added or dropped turns one into the other.
pub(crate) fn one_slip(one: &str, other: &str) -> bool {
    let one: Vec<char> = one.chars().collect();
    let other: Vec<char> = other.chars().collect();
    let longest = one.len().max(other.len());
    if one == other || one.len().abs_diff(other.len()) > 1 {
        return false;
    }
    let head = one.iter().zip(&other).take_while(|(a, b)| a == b).count();
    let ends = one[head..].iter().rev().zip(other[head..].iter().rev());
    head + ends.take_while(|(a, b)| a == b).count() + 1 >= longest
}

/// The fewest letters of a label that is looked for within longer words, and
/// whose nearly equal copies make it unsure.
pub(crate) const LONG_ENOUGH: usize = 5;

/// The labels that runs of words are followed for.
pub(crate) struct Sought {
    labels: Vec<Vec<char>>,
    /// Whether a run one letter off a long label counts too.
    slips: bool,
}

impl Sought {
    pub(crate) fn new(labels: &[String], slips: bool) -> Self {
        let each = labels.iter().map(|one| one.chars().collect::<Vec<_>>());
        let labels = each.filter(|one| one.len() <= LONGEST_LABEL).collect();
        Self { labels, slips }
    }

    /// Whether a run that reads `run` so far can still become one of them.
    pub(crate) fn may_become(&self, run: &str) -> bool {
        let run: Vec<char> = run.chars().collect();
        self.labels.iter().any(|label| self.begins(label, &run))
    }

    fn begins(&self, label: &[char], run: &[char]) -> bool {
        let same = label.iter().zip(run).take_while(|(a, b)| a == b).count();
        if same == run.len() {
            return true;
        }
        let from = |at: usize| label.get(at..).unwrap_or_default();
        let (over, rest) = (&run[same..], &run[same + 1..]);
        self.slips
            && label.len() >= LONG_ENOUGH
            && (from(same + 1).starts_with(rest)
                || from(same).starts_with(rest)
                || from(same + 1).starts_with(over))
    }
}
