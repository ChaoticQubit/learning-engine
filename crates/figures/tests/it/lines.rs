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
