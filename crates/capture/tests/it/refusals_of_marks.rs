use capture::{CaptureError, Frame, PageWords, find_marks};

use crate::page::Page;

#[test]
fn more_than_three_frames_and_words_past_the_page_are_refused() {
    let page = Page::new();
    let picture = page.picture();
    let frame = Frame {
        picture: &picture,
        lines: &page.lines,
    };
    let all = PageWords {
        count: 63,
        furniture: &[],
    };
    let refused = find_marks(&[frame; 4], &all).unwrap_err();
    assert_eq!(refused, CaptureError::TooManyFrames { frames: 4 });
    let short = PageWords { count: 3, ..all };
    let refused = find_marks(&[frame], &short).unwrap_err();
    assert_eq!(refused, CaptureError::PageWord { word: 3 });
}
