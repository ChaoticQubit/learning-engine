use contract::{PageIndex, PageState, VideoPage};
use ui::gave_nothing;

fn page(number: u32, state: PageState) -> VideoPage {
    VideoPage {
        number,
        page: (state == PageState::NoMarks).then(|| PageIndex::new(number)),
        state,
    }
}

#[test]
fn what_gave_nothing_is_counted_with_its_reason() {
    use PageState::{MarksFound, NoMarks, NotReadable, SeveralPages, TooFewFrames};
    let pages = [
        page(0, MarksFound),
        page(1, TooFewFrames),
        page(2, TooFewFrames),
        page(3, NotReadable),
        page(4, SeveralPages),
        page(5, NoMarks),
    ];
    let found = gave_nothing(&pages);
    let said = [
        "2 moments were too blurred",
        "1 moment could not be read",
        "1 moment showed more than one page",
        "1 page had no mark",
    ];
    assert_eq!(found, said);
}

#[test]
fn a_video_that_gave_marks_everywhere_has_nothing_to_tell() {
    let found = gave_nothing(&[page(0, PageState::MarksFound)]);
    assert!(found.is_empty());
}
