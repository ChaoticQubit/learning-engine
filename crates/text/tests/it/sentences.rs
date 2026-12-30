use text::{sentences, word_spans};

fn read(text: &str, spans: Vec<std::ops::Range<usize>>) -> Vec<&str> {
    spans.into_iter().map(|span| &text[span]).collect()
}

#[test]
fn a_full_stop_of_an_abbreviation_ends_no_sentence() {
    let text = "See Fig. 2 of Dr. Lee. It grows.";
    let got = read(text, sentences(text));
    assert_eq!(got, ["See Fig. 2 of Dr. Lee.", "It grows."]);
}

#[test]
fn a_word_divided_at_a_line_end_stays_whole() {
    let text = "exam-\nple of it";
    let got = read(text, word_spans(text));
    assert_eq!(got, ["exam-\nple", "of", "it"]);
}
