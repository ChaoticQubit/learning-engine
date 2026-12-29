use gateway_pdf::LONGEST_TITLE;

use crate::outline_file::{good, lines, listed, outline};

/// The titles given for entries whose titles are these PDF strings.
fn titles(strings: &[&str]) -> Vec<String> {
    let entry = |title: &&str| format!("/Title {title} /Dest [3 0 R /Fit]");
    let items: Vec<String> = strings.iter().map(entry).collect();
    let outline = outline(listed("", &[], &items));
    let entries = outline.entries().iter();
    entries.map(|entry| entry.title().to_owned()).collect()
}

/// Each string is read as the title beside it.
fn reads_as(cases: &[(&str, &str)]) {
    let (strings, expected): (Vec<&str>, Vec<&str>) = cases.iter().copied().unzip();

    assert_eq!(titles(&strings), expected);
}

#[test]
fn a_title_is_read_in_the_encodings_of_a_pdf() {
    let cases = [
        ("(Chapter 1)", "Chapter 1"),
        ("<E9 41 80 93 A0 18 84 85>", "éA•ﬁ€˘\u{2014}\u{2013}"),
        ("<41 7F 9F AD 42>", "A\u{fffd}\u{fffd}\u{fffd}B"),
        ("<FEFF 00E9 0020 6F22 D834DD1E>", "é 漢𝄞"),
        ("<FFFE E900 4100>", "éA"),
        ("<EFBBBF C3A9 41>", "éA"),
        ("<FEFF 001B 0065 006E 001B 0041>", "A"),
        ("<FEFF D800 0041 00>", "\u{fffd}A"),
    ];
    reads_as(&cases);
}

#[test]
fn white_space_and_hidden_characters_are_cleaned() {
    let cases = [
        ("(  a \\t\\r\\n b  )", "a b"),
        ("<FEFF 00A0 0041 3000 0042 2028>", "A B"),
        ("<41 00 01 42>", "A B"),
        ("<FEFF 202E 0041 2066 0042 FEFF>", "AB"),
    ];
    reads_as(&cases);
}

#[test]
fn a_long_title_is_cut() {
    let plain = format!("({})", "a".repeat(LONGEST_TITLE + 100));
    let spaced = format!("({})", "a ".repeat(LONGEST_TITLE));
    let padded = format!("({}end)", " ".repeat(100_000));

    let made = titles(&[&plain, &spaced, &padded]);

    assert_eq!(made[0], "a".repeat(LONGEST_TITLE));
    assert_eq!(made[1], "a ".repeat(LONGEST_TITLE / 2).trim_end());
    assert_eq!(made.len(), 2);
}

#[test]
fn a_title_given_as_an_object_of_its_own_is_read() {
    let items = ["/Title 6 0 R /Dest [3 0 R /Fit]".to_owned(), good("b")];

    let outline = outline(listed("", &["(a)".to_owned()], &items));

    assert_eq!(lines(&outline), [("a", 0, 0), ("b", 0, 1)]);
}
