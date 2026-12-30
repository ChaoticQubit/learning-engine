use contract::{CharRange, MarkKind, MarkRanges, MarkWords, NewMark, PageIndex, Sureness};
use gateway_store::{FilmedPage, FilmedPageError, PageReading};
use pinned::uuid;

pub(crate) fn one_character_mark(number: u128) -> NewMark {
    let range = CharRange::new(0, 1).expect("a range");
    NewMark {
        id: contract::Id::from_uuid(uuid(&format!("{number:032x}"))),
        kind: MarkKind::Underline,
        ranges: MarkRanges::try_from(vec![range]).expect("one range"),
        words: MarkWords::try_from("a".to_owned()).expect("a word"),
        sure: Sureness::try_from(1.0).expect("sure"),
    }
}

fn read(marks: Vec<NewMark>) -> PageReading {
    PageReading::Read {
        page: PageIndex::new(0),
        marks,
        few_frames: false,
    }
}

fn marks(count: u128) -> Vec<NewMark> {
    (0..count).map(one_character_mark).collect()
}

#[test]
fn a_video_has_at_most_5000_pages() {
    assert!(FilmedPage::new(4999, PageReading::NotReadable).is_ok());
    let past = FilmedPage::new(5000, PageReading::NotReadable);
    assert_eq!(past, Err(FilmedPageError::PastTheMostPages));
}

#[test]
fn a_page_gives_at_most_100_marks_each_with_an_id_of_its_own() {
    assert!(FilmedPage::new(0, read(marks(100))).is_ok());
    let many = FilmedPage::new(0, read(marks(101)));
    assert_eq!(many, Err(FilmedPageError::TooManyMarks));
    let twice = [marks(2), marks(1)].concat();
    let twice = FilmedPage::new(0, read(twice));
    assert_eq!(twice, Err(FilmedPageError::SameIdTwice));
}
