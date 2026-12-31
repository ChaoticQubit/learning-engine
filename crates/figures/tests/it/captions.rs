//! Captions by their word and number.

use figures::parts::{Area, Caption, Kind, blocks, captions, lines, number_end, start};
use figures::{MOST_CAPTION_LETTERS, MOST_CAPTIONS};

use crate::hand::written;

const TEXT_SIZE: f32 = 10.0;

fn found(letters: Vec<Vec<gateway_pdf::Letter>>, rules: &[Area]) -> Option<Vec<Caption>> {
    let lines = lines(&letters.concat());
    captions(&lines, &blocks(&lines), rules, TEXT_SIZE)
}

#[test]
fn words_of_five_languages_name_a_figure_or_a_table() {
    let cases = [
        ("Figure 1-1: Parts", Kind::Figure, "1-1"),
        ("Fig. 3. Parts", Kind::Figure, "3"),
        ("Figura 2.4 Partes", Kind::Figure, "2.4"),
        ("Abbildung 7: Teile", Kind::Figure, "7"),
        ("TABLE IV. PARTS", Kind::Table, "IV"),
        ("Tableau F-1 Pièces", Kind::Table, "F-1"),
        ("Tabelle 6A Teile", Kind::Table, "6A"),
        ("Tabella 5 Pompe", Kind::Table, "5"),
    ];
    for (text, kind, label) in cases {
        let begun = start(text).expect(text);
        assert_eq!((begun.kind, begun.label.as_str()), (kind, label), "{text}");
    }
}

#[test]
fn a_sentence_that_starts_with_the_word_is_no_caption() {
    assert_eq!(start("Figure 3 shows the pumps."), None);
    assert_eq!(start("Figures are useful."), None);
}

#[test]
fn a_caption_goes_on_until_a_rule() {
    let letters = vec![
        written("Table 2. What the pumps", 50.0, 100.0, 9.0),
        written("move in a day", 50.0, 111.0, 9.0),
        written("Pump Water Oil", 50.0, 122.0, 9.0),
    ];
    let rule = Area::new(50.0, 114.0, 200.0, 114.5);
    let found = found(letters, &[rule]).expect("few captions");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].text, "Table 2. What the pumps move in a day");
}

#[test]
fn a_line_of_running_text_that_flows_into_the_word_is_no_caption() {
    let letters = vec![
        written("and all of it can be seen in", 50.0, 100.0, 10.0),
        written("Figure 2. The next words of", 50.0, 112.0, 10.0),
        written("the same long paragraph go on", 50.0, 124.0, 10.0),
    ];
    assert_eq!(found(letters, &[]), Some(Vec::new()));
}

#[test]
fn a_list_of_figures_has_no_captions() {
    let letters = vec![
        written("Figure 1. Pumps ........ 4", 50.0, 100.0, 9.0),
        written("Figure 2. Tanks 6", 50.0, 130.0, 9.0),
        written("Figure 3. Sinks", 50.0, 160.0, 9.0),
        written("9", 500.0, 160.0, 9.0),
    ];
    assert_eq!(found(letters, &[]), Some(Vec::new()));
}

fn told(letters: Vec<Vec<gateway_pdf::Letter>>) -> Vec<String> {
    let found = found(letters, &[]).expect("few captions");
    found.into_iter().map(|caption| caption.text).collect()
}

#[test]
fn captions_that_end_in_a_number_are_no_list_when_they_stand_apart() {
    let titles = ["Table 1. Results for 2024", "Table 2. Results for 2025"];
    let letters = vec![
        written(titles[0], 50.0, 100.0, 9.0),
        written(titles[1], 50.0, 300.0, 9.0),
    ];
    assert_eq!(told(letters), titles);
}

#[test]
fn a_caption_at_the_right_of_its_number_goes_on_below() {
    let letters = vec![
        written("Figure 1.", 50.0, 100.0, 9.0),
        written("The pumps and their", 110.0, 100.0, 9.0),
        written("pipes in the building", 110.0, 111.0, 9.0),
    ];
    assert_eq!(
        told(letters),
        ["Figure 1. The pumps and their pipes in the building"]
    );
}

#[test]
fn a_caption_ends_where_one_without_a_sign_begins() {
    let titles = ["Figure 1. Short.", "Figure 2 Pumps"];
    let letters = vec![
        written(titles[0], 50.0, 100.0, 9.0),
        written(titles[1], 50.0, 111.0, 9.0),
    ];
    assert_eq!(told(letters), titles);
}

fn many(count: usize) -> Vec<Vec<gateway_pdf::Letter>> {
    (0..count)
        .map(|at| {
            let base = 20.0 + 20.0 * at as f32;
            written(&format!("Figure {}. Pumps", at + 1), 50.0, base, 9.0)
        })
        .collect()
}

#[test]
fn more_captions_than_a_page_may_have_are_refused() {
    let most = found(many(MOST_CAPTIONS), &[]).expect("still few");
    assert_eq!(most.len(), MOST_CAPTIONS);
    assert_eq!(found(many(MOST_CAPTIONS + 1), &[]), None);
}

#[test]
fn a_long_caption_is_cut_between_letters() {
    let long = format!("Figure 1. {}", "é".repeat(2 * MOST_CAPTION_LETTERS));
    let found = found(vec![written(&long, 0.0, 100.0, 0.2)], &[]).expect("one");
    assert_eq!(found[0].text.chars().count(), MOST_CAPTION_LETTERS);
}

#[test]
fn a_number_is_read_up_to_nine_characters() {
    assert_eq!(number_end("123456789: Parts".chars()), Some(9));
    assert_eq!(number_end("1234567890".chars()), None);
    assert_eq!(number_end("IIIIIIIII".chars()), Some(9));

    let mut taken = 0;
    let long = std::iter::repeat_n('I', 10_000).inspect(|_| taken += 1);

    assert_eq!(number_end(long), None);
    assert!(taken <= 11, "{taken} letters were read");
}
