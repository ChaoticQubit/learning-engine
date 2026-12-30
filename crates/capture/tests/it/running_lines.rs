use capture::RunningLines;

/// A page with a head, four lines of its own and a foot.
fn page(number: usize, foot: &str) -> String {
    let own = "x".repeat(number);
    format!(
        "Rivers and Deltas\nwater {own} drops\nits load {own} at\nevery {own} bend\nand {own} more\n{foot} | {number}"
    )
}

fn book() -> Vec<String> {
    (1..=6).map(|number| page(number, "Slow Water")).collect()
}

fn running(pages: &[String]) -> RunningLines {
    RunningLines::of_book(pages.iter().map(String::as_str))
}

#[test]
fn the_words_of_a_head_and_a_foot_that_return_are_named() {
    let pages = book();

    let words = running(&pages).words_of(&pages[0]);

    assert_eq!(words, [0, 1, 2, 16, 17, 18]);
}

#[test]
fn a_foot_on_one_page_of_those_filmed_is_known_from_the_whole_book() {
    let pages = book();
    let lines = running(&pages);
    let alone = "Some other text of one page\nSlow Water | 40";

    assert_eq!(lines.words_of(alone), [6, 7, 8]);
}

#[test]
fn a_line_that_returns_in_the_middle_of_pages_is_text() {
    let pages: Vec<String> = (1..=6)
        .map(|n| {
            let own = "y".repeat(n);
            format!("a {own}\nb {own}\nthe same sentence again\nc {own}\nd {own}")
        })
        .collect();

    assert_eq!(running(&pages).words_of(&pages[0]), Vec::<u32>::new());
}

#[test]
fn a_line_on_two_pages_only_is_text() {
    let pages = vec![page(1, "Short Part"), page(2, "Short Part")];

    assert_eq!(running(&pages).words_of(&pages[0]), Vec::<u32>::new());
}

#[test]
fn a_page_number_alone_at_an_edge_is_named_and_one_in_the_text_is_not() {
    let text = "one\ntwo\n1984\nthree\n27";

    assert_eq!(running(&[]).words_of(text), [4]);
}

#[test]
fn a_line_too_long_to_be_a_head_is_text() {
    let long = "word ".repeat(40);
    let pages = vec![long.clone(), long.clone(), long.clone()];

    assert_eq!(running(&pages).words_of(&long), Vec::<u32>::new());
}

#[test]
fn a_line_of_text_above_the_foot_is_text_though_it_returns() {
    let pages: Vec<String> = (1..=6)
        .map(|n| {
            let own = "y".repeat(n);
            format!("a {own}\nb {own}\nc {own}\nof this and that\nSlow Water | {n}")
        })
        .collect();

    assert_eq!(running(&pages).words_of(&pages[0]), [10, 11, 12]);
}

#[test]
fn a_head_next_to_a_page_number_on_its_own_line_is_named() {
    let pages: Vec<String> = (1..=6)
        .map(|n| {
            let own = "y".repeat(n);
            format!("{n}\nRivers and Deltas\na {own}\nb {own}\nSlow Water\n{n}")
        })
        .collect();

    let words = running(&pages).words_of(&pages[0]);

    assert_eq!(words, [0, 1, 2, 3, 8, 9, 10]);
}

#[test]
fn empty_lines_around_a_page_do_not_hide_its_head_and_foot() {
    let plain = book();
    let around = |page: &String| format!("\n \n{page}\n\n");
    let spaced: Vec<String> = plain.iter().map(around).collect();
    let named = |pages: &[String]| running(pages).words_of(&pages[0]);

    assert_eq!(named(&spaced), named(&plain));
    assert_eq!(running(&[]).words_of("body\n27\n"), [1]);
}
