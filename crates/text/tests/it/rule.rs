use text::{Closeness, Phrase, composed, one_line};

fn found(expected: &str, typed: &str) -> Closeness {
    Phrase::new(expected).compare(&Phrase::new(typed))
}

#[test]
fn only_what_never_means_anything_is_the_same() {
    for (expected, typed) in [
        ("Mitochondria", " mitochondria. "),
        ("caf\u{e9}", "cafe\u{301}"),
        ("cell wall", "cell \t\n wall"),
        ("cooperate", "co\u{ad}op\u{200b}er\u{feff}ate"),
        (
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
            "\u{200f}\u{5e9}\u{5dc}\u{5d5}\u{5dd}\u{200e}",
        ),
        ("don't", "don\u{2019}t"),
        ("\"cell\"", "\u{201c}cell\u{201d}"),
        ("-5", "\u{2212}5"),
        ("1939\u{2013}1945", "1939-1945"),
        ("cell", "cell,"),
        ("cell", "cell;"),
        ("cell", "cell:"),
        ("cell", "cell ."),
        ("The Cell", "the cell"),
        ("Paris", "PARIS"),
    ] {
        assert_eq!(
            found(expected, typed),
            Closeness::Same,
            "{expected} {typed}"
        );
    }
}

const NEAR: [(&str, &str); 31] = [
    ("asexual", "sexual"),
    ("alkane", "alkene"),
    ("a\u{f1}o", "ano"),
    ("x^-1", "x-1"),
    ("x\u{207b}\u{b9}", "x-1"),
    ("- 5", "5"),
    ("5", "- 5"),
    ("-5", "- 5"),
    ("n!", "n"),
    ("x - y", "xy"),
    ("[0,1]", "(0,1)"),
    ("x\u{b2}", "x\u{2082}"),
    ("COVID-19", "COVID 19"),
    ("COVID-19", "COVID19"),
    ("carbon-14", "carbon 14"),
    ("1939\u{2013}1945", "1939 - 1945"),
    ("2.50", "2.5"),
    ("5.0", "5"),
    ("50%", "50 %"),
    ("-itis", "itis"),
    ("hyper-", "hyper"),
    ("Stra\u{df}e", "Strasse"),
    ("c\u{153}ur", "coeur"),
    ("C\u{e6}sar", "Caesar"),
    ("\u{141}\u{f3}d\u{17a}", "Lodz"),
    ("hola", "\u{a1}Hola!"),
    ("cell", "cell!"),
    ("cell", "cell.."),
    ("Aa", "aa"),
    ("CO", "Co"),
    ("DNA", "dna"),
];

#[test]
fn a_near_text_is_neither_the_same_nor_another() {
    for (expected, typed) in NEAR {
        for (one, other) in [(expected, typed), (typed, expected)] {
            let closeness = found(one, other);
            assert!(
                matches!(closeness, Closeness::Typo | Closeness::Unclear),
                "{one} {other}: {closeness:?}"
            );
        }
    }
}

#[test]
fn what_the_rule_does_not_reach_stays_another_text() {
    for (expected, typed) in [
        ("4", "four"),
        ("\u{fc}ber", "ueber"),
        ("l'ADN", "ADN"),
        ("5", ".5"),
        ("^", ""),
        ("<", ">"),
        ("cat", "car"),
    ] {
        assert_eq!(
            found(expected, typed),
            Closeness::Different,
            "{expected} {typed}"
        );
    }
}

#[test]
fn composed_text_is_trimmed_and_in_one_form() {
    assert_eq!(composed(" cafe\u{301}\n"), "caf\u{e9}");
    assert_eq!(composed("n!"), "n!");
    assert_ne!(composed("AA"), composed("Aa"));
}

#[test]
fn one_line_holds_only_what_is_seen() {
    let odd = " a\r\n\tb\u{0}c \u{202e} d\u{200b}\u{85}cafe\u{301} ";
    assert_eq!(one_line(odd), "a bc d caf\u{e9}");
}
