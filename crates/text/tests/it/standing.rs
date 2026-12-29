use text::stands_in;

const PASSAGE: &str = "The first fact for us, then, as psychol-\nogists, is that \u{201c}think-\ning\u{201d} goes on.  Habit is a well-\nknown fly\u{ad}\nwheel of society; we aren't unable to act.";

#[test]
fn words_of_the_passage_stand_in_it_however_they_are_spaced() {
    for words in [
        "The first fact for us",
        "the first   fact\nfor us.",
        "as psychologists, is that",
        "as psychol-\nogists",
        "that \"thinking\" goes on",
        "\"Habit is a well-known flywheel of society;\"",
        "a wellknown flywheel",
        "we aren't unable to act",
    ] {
        assert!(stands_in(PASSAGE, words), "{words:?}");
    }
}

#[test]
fn words_that_differ_from_the_passage_do_not() {
    for words in [
        "The first fact for as",
        "The first facts for us",
        "first fact, for us",
        "as psychol ogists",
        "Habit is the flywheel",
        "Habit is a well known",
        "rst fact for us",
        "The first fact for u",
        "we are unable to act",
        "we aren",
        "able to act",
        "as psychol",
        "",
        " . ",
    ] {
        assert!(!stands_in(PASSAGE, words), "{words:?}");
    }
}

#[test]
fn a_dash_at_a_line_end_is_not_a_broken_word() {
    let passage = "one thing\u{2014}\nanother thing";
    assert!(stands_in(passage, "thing- another"));
    assert!(!stands_in(passage, "one thinganother"));
}
