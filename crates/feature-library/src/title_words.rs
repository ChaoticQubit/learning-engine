/// The largest number that is read as that of a chapter, so a year is none.
const MOST_CHAPTERS: u32 = 200;

const FRONT: [&str; 17] = [
    "abstract",
    "brief contents",
    "contents",
    "contents at a glance",
    "copyright",
    "cover",
    "dedication",
    "detailed contents",
    "epigraph",
    "foreword",
    "front cover",
    "half title",
    "keywords",
    "list of figures",
    "preface",
    "table of contents",
    "title page",
];
const FRONT_STARTS: [&str; 4] = ["foreword ", "list of tables", "preface ", "praise for "];
const BACK: [&str; 15] = [
    "acronyms",
    "afterword",
    "answer key",
    "answers",
    "author index",
    "back cover",
    "bibliography",
    "colophon",
    "further reading",
    "glossary",
    "index",
    "notes",
    "references",
    "references cited",
    "subject index",
];
/// Words that stand at the one end of one book and at the other of the next.
const EITHER: [&str; 6] = [
    "about the author",
    "about the authors",
    "about the technical reviewer",
    "about this book",
    "acknowledgements",
    "acknowledgments",
];
const WORDS: [&str; 20] = [
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];

/// What a title says about its entry, before where it stands is looked at.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Named {
    Front,
    Back,
    Either,
    Part,
    Chapter,
    /// Starts with this number alone, as `3.` or `3`.
    Numbered(u32),
    Plain,
}

pub(crate) fn named(title: &str) -> Named {
    let lower = title.to_lowercase();
    let lower = lower.trim_end_matches(['.', ':']);
    let mut words = lower.split_whitespace();
    let first = words.next().unwrap_or_default();
    let second = words.next();
    let counted = second.is_some_and(|word| number(word).is_some());
    match first {
        "appendix" | "appendices" | "annex" => Named::Back,
        "part" if counted => Named::Part,
        "chapter" if counted => Named::Chapter,
        _ if FRONT.contains(&lower) => Named::Front,
        _ if FRONT_STARTS.iter().any(|start| lower.starts_with(start)) => Named::Front,
        _ if BACK.contains(&lower) || lower.starts_with("glossary of ") => Named::Back,
        _ if EITHER.contains(&lower) => Named::Either,
        _ => leading(first, second.is_some()),
    }
}

/// The number before the dot of each part of `3.1`, when the title starts so.
pub(crate) fn major(title: &str) -> Option<u32> {
    let first = title.split_whitespace().next()?.trim_end_matches('.');
    let (major, minor) = first.split_once('.')?;
    minor.split('.').next()?.parse::<u32>().ok()?;
    major.parse().ok()
}

fn leading(first: &str, followed: bool) -> Named {
    let digits = first.trim_end_matches(['.', ':']);
    match digits.parse() {
        Ok(number @ 1..=MOST_CHAPTERS) if followed => Named::Numbered(number),
        _ => Named::Plain,
    }
}

/// A number written in digits, in Roman letters or as a word.
fn number(word: &str) -> Option<u32> {
    let word = word.trim_end_matches(['.', ',', ':', '-']);
    let spelled = || (1..).zip(WORDS).find(|(_, spelled)| *spelled == word);
    let roman = || !word.is_empty() && word.chars().all(|letter| "ivxl".contains(letter));
    word.parse()
        .ok()
        .or_else(|| spelled().map(|(number, _)| number))
        .or_else(|| roman().then_some(0))
}
