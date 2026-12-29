use ui::{Found, find_page, page_name, place_name};

fn labels(printed: &[&str]) -> Vec<Option<String>> {
    let label = |text: &&str| (!text.is_empty()).then(|| (*text).to_owned());
    printed.iter().map(label).collect()
}

#[test]
fn a_page_is_called_by_the_number_printed_on_it() {
    let book = labels(&["", "i", "ii", "1", "2"]);

    assert_eq!(page_name(4, &book), "Page 2");
    assert_eq!(page_name(1, &book), "Page i");
    assert_eq!(page_name(0, &book), "Sheet 1 of the PDF");
}

#[test]
fn a_book_without_labels_has_only_sheets() {
    assert_eq!(page_name(45, &labels(&[""; 80])), "Sheet 46 of the PDF");
    assert_eq!(page_name(45, &[]), "Sheet 46 of the PDF");
}

#[test]
fn a_typed_number_is_the_printed_one() {
    let book = labels(&["i", "ii", "1", "2", "3", "1"]);

    assert_eq!(find_page(" 2 ", &book), Found::Page(3));
    assert_eq!(find_page("ii", &book), Found::Page(1));
    assert_eq!(find_page("II", &book), Found::Page(1));
    assert_eq!(find_page("1", &book), Found::Page(2), "the first of them");
}

#[test]
fn a_capital_that_is_printed_wins_over_the_small_letter() {
    let book = labels(&["a", "A"]);

    assert_eq!(find_page("A", &book), Found::Page(1));
}

#[test]
fn a_number_no_page_carries_offers_the_sheet_of_that_number() {
    let book = labels(&["i", "ii", "1", "2"]);

    assert_eq!(find_page("4", &book), Found::Sheet(3));
    assert_eq!(find_page("5", &book), Found::Nothing);
    assert_eq!(find_page("xl", &book), Found::Nothing);
    assert_eq!(find_page("", &book), Found::Nothing);
}

#[test]
fn a_book_without_labels_is_gone_through_by_its_sheets() {
    let book = labels(&["", "", ""]);

    assert_eq!(find_page("3", &book), Found::Page(2));
    assert_eq!(find_page("4", &book), Found::Nothing);
    assert_eq!(find_page("0", &book), Found::Nothing);
}

#[test]
fn the_place_in_a_book_is_said_with_the_number_of_its_pages() {
    let numbered = [None, Some("iv".to_owned()), Some("22".to_owned())];
    assert_eq!(place_name(2, &numbered), "Page 22 of 3");
    assert_eq!(place_name(0, &numbered), "Sheet 1 of 3");
}

#[test]
fn a_page_with_a_name_in_place_of_a_number_goes_by_that_name() {
    let named = ["Cover", "Back Cover", "xii", "A-3", "D"].map(|it| Some(it.to_owned()));
    assert_eq!(page_name(0, &named), "Cover");
    assert_eq!(page_name(1, &named), "Back Cover");
    assert_eq!(page_name(2, &named), "Page xii");
    assert_eq!(page_name(3, &named), "Page A-3");
    assert_eq!(page_name(4, &named), "Page D");
    assert_eq!(place_name(0, &named), "Cover, 1 of 5");
}
