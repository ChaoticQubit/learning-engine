use contract::{CharRange, ModelState, PageView, PageWord, Rect};
use ui::{About, BackendError, Offer, Target, offer};

fn range(start: u32, end: u32) -> CharRange {
    CharRange::new(start, end).expect("a range")
}

fn page(ranges: &[(u32, u32)]) -> PageView {
    let word = |&(start, end): &(u32, u32)| PageWord {
        range: range(start, end),
        place: Rect::new(0.1, 0.1, 0.2, 0.12).expect("a place"),
    };
    PageView {
        text: "one two ten".to_owned(),
        words: ranges.iter().map(word).collect(),
    }
}

fn text() -> PageView {
    page(&[(1, 3), (4, 7), (8, 11)])
}

fn there(ready: bool) -> Result<ModelState, BackendError> {
    Ok(ModelState { ready })
}

fn asks(about: About, range: CharRange) -> Offer {
    Offer::Ask(Target { about, range })
}

#[test]
fn without_picked_words_the_whole_page_is_asked_about() {
    let offered = offer(Some(&there(true)), &text(), None);

    assert_eq!(offered, asks(About::Page, range(1, 11)));
}

#[test]
fn picked_words_are_asked_about_instead_of_the_page() {
    let offered = offer(Some(&there(true)), &text(), Some(range(4, 7)));

    assert_eq!(offered, asks(About::Picked, range(4, 7)));
}

#[test]
fn a_page_without_text_has_nothing_to_read_with_or_without_a_model() {
    let lost = Err(BackendError::NotThere);
    for model in [None, Some(&there(true)), Some(&there(false)), Some(&lost)] {
        assert_eq!(offer(model, &page(&[]), None), Offer::NothingToRead);
    }
}

#[test]
fn what_is_known_of_the_model_is_said_without_picked_words_too() {
    let lost = Err(BackendError::NotThere);
    for picked in [None, Some(range(4, 7))] {
        assert_eq!(offer(None, &text(), picked), Offer::Looking);
        assert_eq!(offer(Some(&there(false)), &text(), picked), Offer::Off);
        assert_eq!(
            offer(Some(&lost), &text(), picked),
            Offer::Failed(BackendError::NotThere)
        );
    }
}

#[test]
fn the_button_and_the_line_before_it_name_what_is_asked_about() {
    assert_eq!(About::Page.button(), "Make questions from this page");
    assert_eq!(
        About::Picked.button(),
        "Make questions from the picked words"
    );
    assert_eq!(About::Page.line(), "About the whole of this page.");
    assert_eq!(About::Picked.line(), "About the words you picked.");
}

#[test]
fn a_page_and_a_selection_too_long_to_quote_are_still_asked_about() {
    let long = page(&[(0, 1500), (1501, 2847)]);
    let selection = Some(range(0, 2600));
    let model = there(true);

    let asked = offer(Some(&model), &long, None);
    assert_eq!(asked, asks(About::Page, range(0, 2847)));
    let asked = offer(Some(&model), &long, selection);
    assert_eq!(asked, asks(About::Picked, range(0, 2600)));
}
