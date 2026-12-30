use contract::{
    CharRange, MarkError, MarkKind, MarkRanges, MarkState, MarkWords, NewMark, PageState, Sureness,
};
use pinned::{A, pinned, refusal, uuid};

fn range(start: u32, end: u32) -> CharRange {
    CharRange::new(start, end).expect("a range")
}

pub(crate) fn ranges(list: &[(u32, u32)]) -> Result<MarkRanges, MarkError> {
    let list: Vec<_> = list.iter().map(|&(a, b)| range(a, b)).collect();
    MarkRanges::try_from(list)
}

fn many(count: u32) -> Vec<(u32, u32)> {
    (0..count).map(|at| (at * 2, at * 2 + 1)).collect()
}

#[test]
fn a_mark_has_from_one_to_64_ranges_in_page_order() {
    assert_eq!(ranges(&[]), Err(MarkError::NoRange));
    assert!(ranges(&many(64)).is_ok());
    assert_eq!(ranges(&many(65)), Err(MarkError::TooManyRanges));
    assert!(ranges(&[(0, 3), (3, 5)]).is_ok());
    assert_eq!(ranges(&[(4, 9), (0, 3)]), Err(MarkError::RangesOutOfOrder));
    assert_eq!(ranges(&[(0, 5), (4, 9)]), Err(MarkError::RangesOutOfOrder));
}

#[test]
fn ranges_count_their_characters_and_those_they_share() {
    let one = ranges(&[(0, 10), (20, 30)]).unwrap();
    let other = ranges(&[(5, 25)]).unwrap();

    assert_eq!(one.characters(), 20);
    assert_eq!(one.shared(&other), 10);
    assert_eq!(other.shared(&one), 10);
    assert_eq!(one.shared(&ranges(&[(10, 20)]).unwrap()), 0);
}

#[test]
fn the_words_of_a_mark_are_between_one_and_20000_characters() {
    let words = |count| MarkWords::try_from("é".repeat(count));

    assert_eq!(words(0), Err(MarkError::NoWords));
    assert_eq!(
        MarkWords::try_from(" \n".to_owned()),
        Err(MarkError::NoWords)
    );
    assert!(words(20_000).is_ok());
    assert_eq!(words(20_001), Err(MarkError::TooManyWords));
}

#[test]
fn how_sure_a_mark_is_lies_from_0_to_1() {
    for sure in [0.0, 0.21, 1.0] {
        assert_eq!(Sureness::try_from(sure).map(Sureness::get), Ok(sure));
    }
    for wrong in [-0.01, 1.01, f32::NAN, f32::INFINITY] {
        assert_eq!(Sureness::try_from(wrong), Err(MarkError::SureOutside));
    }
}

#[test]
fn a_mark_does_not_show_the_words_of_the_book() {
    let words = MarkWords::try_from("secret".to_owned()).unwrap();

    assert_eq!(format!("{words:?}"), "MarkWords(6 characters)");
}

#[test]
fn a_new_mark_is_read_with_its_limits() {
    let mark = NewMark {
        id: contract::HighlightId::from_uuid(uuid(A)),
        kind: MarkKind::MarginLine,
        ranges: ranges(&[(1, 4)]).unwrap(),
        words: MarkWords::try_from("abc".to_owned()).unwrap(),
        sure: Sureness::try_from(0.5).expect("sure"),
    };
    let json = format!(
        r#"{{"id":"{A}","kind":"margin-line","ranges":[{{"start":1,"end":4}}],"words":"abc","sure":0.5}}"#
    );
    pinned(mark, &json);
    let none = json.replace(r#"[{"start":1,"end":4}]"#, "[]");
    assert!(refusal::<NewMark>(&none).contains("no range"));
    let silent = json.replace(r#""abc""#, r#""""#);
    assert!(refusal::<NewMark>(&silent).contains("no words"));
}

#[test]
fn every_kind_and_state_of_a_mark_and_of_a_page_has_its_word() {
    pinned(MarkKind::Underline, r#""underline""#);
    pinned(MarkKind::Highlight, r#""highlight""#);
    pinned(MarkState::Waiting, r#""waiting""#);
    pinned(MarkState::Kept, r#""kept""#);
    pinned(MarkState::Removed, r#""removed""#);
    pinned(PageState::MarksFound, r#""marks-found""#);
    pinned(PageState::NoMarks, r#""no-marks""#);
    pinned(PageState::TooFewFrames, r#""too-few-frames""#);
    pinned(PageState::NotReadable, r#""not-readable""#);
    pinned(PageState::SeveralPages, r#""several-pages""#);
}
