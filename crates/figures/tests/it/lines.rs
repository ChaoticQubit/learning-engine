//! Words on one baseline become one line.

use figures::parts::{blocks, lines};

use crate::hand::written;

fn texts(letters: Vec<Vec<gateway_pdf::Letter>>) -> Vec<String> {
    let found = lines(&letters.concat());
    found.iter().map(|line| line.text.clone()).collect()
}

#[test]
fn a_gap_parts_words_and_a_wide_one_parts_lines() {
    let near = written("Figure", 50.0, 100.0, 10.0);
    let word = written("2.", 85.0, 100.0, 10.0);
    let far = written("cell", 300.0, 100.0, 10.0);
    assert_eq!(texts(vec![near, word, far]), ["Figure 2.", "cell"]);
}

#[test]
fn pieces_written_out_of_order_are_joined_from_left_to_right() {
    let behind = written("pump", 68.0, 100.0, 10.0);
    let below = written("Text", 50.0, 130.0, 10.0);
    let first = written("The", 50.0, 100.0, 10.0);
    assert_eq!(texts(vec![behind, below, first]), ["The pump", "Text"]);
}

#[test]
fn a_word_written_in_pieces_out_of_order_stays_one_word() {
    let behind = written("ure 2. Pumps", 65.0, 100.0, 10.0);
    let first = written("Fig", 50.0, 100.0, 10.0);
    let found = lines(&[behind, first].concat());
    assert_eq!(found[0].text, "Figure 2. Pumps");
    assert_eq!((found.len(), found[0].words), (1, 3));
}

#[test]
fn a_letter_that_cannot_be_read_does_not_part_its_word() {
    let unread = |across| {
        let mut letters = written("x", across, 100.0, 10.0);
        letters[0].text.clear();
        letters
    };
    let word = vec![
        written("a", 50.0, 100.0, 10.0),
        unread(55.0),
        written("b", 60.0, 100.0, 10.0),
    ];
    let words = vec![
        written("a", 50.0, 100.0, 10.0),
        unread(58.0),
        written("b", 63.0, 100.0, 10.0),
    ];
    assert_eq!(
        (texts(word), texts(words)),
        (vec!["ab".to_owned()], vec!["a b".to_owned()])
    );
}

#[test]
fn a_sentence_that_names_a_figure_stays_one_line() {
    let sentence = "as shown in Figure 3. The pump";
    assert_eq!(
        texts(vec![written(sentence, 50.0, 100.0, 10.0)]),
        [sentence]
    );
}

#[test]
fn a_caption_is_not_joined_to_what_stands_before_it() {
    let before = written("x", 50.0, 100.0, 10.0);
    let caption = written("Figure 3. Pumps", 57.0, 100.0, 10.0);
    let found = texts(vec![caption, before]);
    assert_eq!(found, ["x", "Figure 3. Pumps"]);
}

#[test]
fn lines_under_each_other_are_one_block() {
    let letters = [
        written("one line of text", 50.0, 100.0, 10.0),
        written("and one more here", 50.0, 112.0, 10.0),
        written("far below the two", 50.0, 200.0, 10.0),
    ]
    .concat();
    let found = lines(&letters);
    let sizes: Vec<usize> = blocks(&found)
        .iter()
        .map(|block| block.lines.len())
        .collect();
    assert_eq!(sizes, [2, 1]);
}
