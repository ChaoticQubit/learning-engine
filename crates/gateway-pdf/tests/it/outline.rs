use std::sync::Arc;

use contract::PageIndex;
use gateway_pdf::{
    LONGEST_TITLE, MOST_ENTRIES, MOST_LEVELS, Outline, OutlineEntry, PdfReader, Spot, ValueError,
};

use crate::FakeReader;

fn entry(title: &str, level: u8) -> Result<OutlineEntry, ValueError> {
    OutlineEntry::new(title.to_owned(), level, PageIndex::new(3), None)
}

fn outline(levels: &[u8]) -> Result<Outline, ValueError> {
    let entries = levels.iter().map(|&level| entry("zyzzyva", level));
    Outline::new(entries.collect::<Result<_, _>>()?)
}

#[test]
fn an_entry_gives_what_it_was_made_of() {
    let spot = Spot::new(None, Some(0.25)).expect("a spot");
    let title = "é".repeat(LONGEST_TITLE);
    let deepest = MOST_LEVELS - 1;

    let made = OutlineEntry::new(title.clone(), deepest, PageIndex::new(7), Some(spot));

    let made = made.expect("an entry");
    assert_eq!((made.title(), made.level()), (title.as_str(), deepest));
    assert_eq!(made.page(), PageIndex::new(7));
    let spot = made.spot().expect("a spot");
    assert_eq!((spot.across(), spot.down()), (None, Some(0.25)));
}

#[test]
fn an_entry_made_wrong_is_refused() {
    let long = "a".repeat(LONGEST_TITLE + 1);
    let cases = [
        (entry("", 0), ValueError::UntidyTitle),
        (entry(" a", 0), ValueError::UntidyTitle),
        (entry("a ", 0), ValueError::UntidyTitle),
        (entry("a  b", 0), ValueError::UntidyTitle),
        (entry("a\nb", 0), ValueError::UntidyTitle),
        (entry("a\u{a0}b", 0), ValueError::UntidyTitle),
        (entry("a\u{7}", 0), ValueError::UntidyTitle),
        (entry(&long, 0), ValueError::TitleTooLong),
        (entry("a", MOST_LEVELS), ValueError::TooDeep),
    ];

    for (row, (made, why)) in cases.into_iter().enumerate() {
        assert_eq!(made, Err(why), "row {row}");
    }
}

#[test]
fn a_spot_is_on_the_page_and_says_something() {
    assert_eq!(Spot::new(None, None), Err(ValueError::EmptySpot));
    for wrong in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
        let refused = Err(ValueError::SpotOutsidePage);
        assert_eq!(Spot::new(Some(wrong), None), refused, "{wrong}");
        assert_eq!(Spot::new(Some(0.5), Some(wrong)), refused, "{wrong}");
    }
}

#[test]
fn a_level_is_at_most_one_below_the_one_before() {
    let refused = |entry| Err(ValueError::SkippedLevel { entry });

    assert_eq!(outline(&[1]).map(drop), refused(0));
    assert_eq!(outline(&[0, 1, 3]).map(drop), refused(2));
    let made = outline(&[0, 1, 2, 0, 1]).expect("an outline");
    assert_eq!(made.entries().len(), 5);
}

#[test]
fn an_outline_holds_no_more_than_the_limit() {
    let full = vec![0; MOST_ENTRIES];
    let over = vec![0; MOST_ENTRIES + 1];

    assert!(outline(&full).is_ok());
    assert_eq!(outline(&over).map(drop), Err(ValueError::TooManyEntries));
}

#[test]
fn debug_prints_no_title() {
    let made = outline(&[0, 1]).expect("an outline");

    assert_eq!(format!("{made:?}"), "Outline { entries: 2 }");
    assert_eq!(
        format!("{:?}", made.entries()[1]),
        "OutlineEntry { characters: 7, level: 1, page: PageIndex(3), spot: None }"
    );
}

#[test]
fn a_reader_that_looks_for_none_gives_an_empty_outline() {
    let document = FakeReader.open(Arc::from([1])).expect("a document");

    assert_eq!(document.outline(), Ok(Outline::default()));
}
