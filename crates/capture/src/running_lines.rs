use std::collections::{HashMap, HashSet};
use std::ops::Range;

use text::spelled;

/// On fewer pages a line that returns may be chance.
const LEAST_PAGES: u32 = 3;
/// A shorter line returns too often in plain text.
const LEAST_LETTERS: usize = 6;
/// The most characters of a line that can be a head or a foot.
const LONGEST: usize = 160;
/// Pages of a book that are looked at.
const MOST_PAGES: usize = 20_000;

/// The heads and feet that return in a book.
#[derive(Clone, Debug)]
pub struct RunningLines {
    keys: HashSet<String>,
}

impl RunningLines {
    /// Takes the text of every page of the book, the lines parted by `\n`.
    pub fn of_book<'a>(pages: impl Iterator<Item = &'a str>) -> Self {
        let mut seen: HashMap<String, u32> = HashMap::new();
        for page in pages.take(MOST_PAGES) {
            let keys: HashSet<String> = edges(page).filter_map(|line| key(line.text)).collect();
            for key in keys {
                *seen.entry(key).or_default() += 1;
            }
        }
        let returning = seen.into_iter().filter(|(_, pages)| *pages >= LEAST_PAGES);
        Self {
            keys: returning.map(|(key, _)| key).collect(),
        }
    }

    /// The numbers of the words of a page that stand in a head or a foot: a
    /// line that returns in the book, or a page number alone. Words are
    /// numbered as [`spelled`] gives them, which is how `align` numbers them.
    pub fn words_of(&self, page: &str) -> Vec<u32> {
        let lines: Vec<Line<'_>> = edges(page).filter(|line| self.holds(line.text)).collect();
        if lines.is_empty() {
            return Vec::new();
        }
        let inside = |at: u32| lines.iter().any(|line| line.span.contains(&(at as usize)));
        let words = (0..).zip(spelled(page));
        words
            .filter_map(|(number, word)| inside(word.start).then_some(number))
            .collect()
    }

    fn holds(&self, line: &str) -> bool {
        number_alone(line) || key(line).is_some_and(|key| self.keys.contains(&key))
    }
}

fn number_alone(line: &str) -> bool {
    let alone = line.trim();
    !alone.is_empty() && alone.chars().all(|sign| sign.is_ascii_digit())
}

/// A line of a page with the characters it stands at.
struct Line<'a> {
    text: &'a str,
    span: Range<usize>,
}

/// The lines where a head or a foot stands: the first and the last of a page
/// that are not empty, and the one next to either if that is a page number
/// alone.
fn edges(page: &str) -> impl Iterator<Item = Line<'_>> {
    let mut start = 0;
    let lines = page.split('\n').map(|text| {
        let span = start..start + text.chars().count();
        start = span.end + 1;
        Line { text, span }
    });
    let lines: Vec<Line<'_>> = lines.filter(|line| !line.text.trim().is_empty()).collect();
    let above = lines.first().is_some_and(|line| number_alone(line.text));
    let below = lines.last().is_some_and(|line| number_alone(line.text));
    let count = lines.len();
    let holds = move |at: usize| {
        at == 0 || at + 1 == count || (above && at == 1) || (below && at + 2 == count)
    };
    let lines = lines.into_iter().enumerate();
    lines.filter_map(move |(at, line)| holds(at).then_some(line))
}

/// A line with every run of other signs than letters as one `#`, so that a
/// line that holds its page number returns. Nothing for a line that is too
/// short or too long to be a head.
fn key(line: &str) -> Option<String> {
    if line.chars().nth(LONGEST).is_some() {
        return None;
    }
    let mut key = String::new();
    for sign in line.chars() {
        if sign.is_alphabetic() {
            key.push(sign);
        } else if !key.ends_with('#') {
            key.push('#');
        }
    }
    let key = key.trim_matches('#');
    (key.chars().count() >= LEAST_LETTERS).then(|| key.to_owned())
}
