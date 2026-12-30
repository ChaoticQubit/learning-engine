//! The figures a text names, and where the sentence that does so ends.

use figures::parts::named;

fn told(text: &str) -> Vec<(String, &str)> {
    let found = named(text).into_iter();
    found.map(|one| (one.label, &text[one.sentence])).collect()
}

#[test]
fn a_sentence_may_end_with_the_number_it_names() {
    for next in [
        "The pump is blue.",
        "It shows the pump.",
        "2024 was warmer.",
    ] {
        let text = format!("See Figure 3. {next}");
        assert_eq!(told(&text), [("3".to_owned(), "See Figure 3.")], "{next}");
    }
}

#[test]
fn a_number_at_the_head_of_a_caption_does_not_end_its_sentence() {
    let text = "Figure 3. Pumps in the hall. They are blue.";
    assert_eq!(
        told(text),
        [("3".to_owned(), "Figure 3. Pumps in the hall.")]
    );
}

#[test]
fn an_entry_of_a_list_of_tables_keeps_its_title_and_dots() {
    let text = "4 Table 2. Base units........ 18 Table 3. Prefixes........ 19";
    let entry = "4 Table 2. Base units........";
    assert_eq!(told(text)[0], ("2".to_owned(), entry));
}

#[test]
fn a_list_of_numbers_goes_on_only_over_commas_and_an_and() {
    let cases: [(&str, &[&str]); 6] = [
        ("Figures 3, 4 and 5 show pumps.", &["3", "4", "5"]),
        ("Figures 3, 4, and 5 show pumps.", &["3", "4", "5"]),
        ("Figures 3 to 5 show pumps.", &["3", "5"]),
        ("(Figure 3) 4 pumps are blue.", &["3"]),
        ("Figure 3 and In the hall", &["3"]),
        ("Figure 3ab shows pumps.", &["3"]),
    ];
    for (text, labels) in cases {
        let found: Vec<String> = told(text).into_iter().map(|one| one.0).collect();
        assert_eq!(found, labels, "{text}");
    }
}

#[test]
fn a_plural_in_capitals_names_figures_too() {
    let found = |text| told(text).len();
    assert_eq!(found("FIGURES 3 and 4 show pumps."), 2);
    assert_eq!(found("TABLES 1 and 2 contain results."), 2);
}
