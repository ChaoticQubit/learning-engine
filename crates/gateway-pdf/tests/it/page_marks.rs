use std::sync::Arc;

use contract::{PageIndex, PageSize};
use gateway_pdf::{
    Baseline, Frame, Letter, MOST_LETTERS, MOST_MARKS, Mark, MarkKind, Marked, PageMarks, PdfReader,
};

use crate::FakeReader;

const SIZE: PageSize = PageSize {
    width: 200.0,
    height: 100.0,
};

fn frame(right: f32) -> Frame {
    Frame::new(0.0, 0.0, right, 10.0).expect("a frame")
}

fn mark(right: f32) -> Mark {
    Mark {
        kind: MarkKind::Fill,
        frame: frame(right),
    }
}

fn letter(right: f32, advance: f32) -> Letter {
    Letter {
        text: "a".to_owned(),
        frame: frame(right),
        size: 12.0,
        baseline: Baseline {
            start: (0.0, 10.0),
            along: (1.0, 0.0),
            advance,
        },
    }
}

#[test]
fn a_reader_that_looks_for_none_offers_no_marks() {
    let document = FakeReader.open(Arc::from([1])).expect("a document");

    assert_eq!(document.marks(PageIndex::new(0)), Ok(PageMarks::NotOffered));
}

#[test]
fn a_frame_is_finite_and_in_order() {
    assert!(Frame::new(1.0, 2.0, 1.0, 2.0).is_some());
    let refused = [
        (-1.0, 0.0, 1.0, 1.0),
        (2.0, 0.0, 1.0, 1.0),
        (0.0, 2.0, 1.0, 1.0),
        (0.0, 0.0, f32::INFINITY, 1.0),
        (0.0, f32::NAN, 1.0, 1.0),
    ];
    for (left, top, right, bottom) in refused {
        assert_eq!(Frame::new(left, top, right, bottom), None);
    }
}

#[test]
fn what_stands_on_a_page_is_inside_it_and_within_the_limits() {
    let marked = |letters, marks| Marked::new(SIZE, letters, marks).is_some();

    assert!(marked(vec![letter(200.0, 5.0)], vec![mark(200.0)]));
    assert!(!marked(vec![letter(201.0, 5.0)], Vec::new()));
    assert!(!marked(vec![letter(9.0, f32::NAN)], Vec::new()));
    assert!(!marked(Vec::new(), vec![mark(201.0)]));
    assert!(marked(Vec::new(), vec![mark(1.0); MOST_MARKS]));
    assert!(!marked(Vec::new(), vec![mark(1.0); MOST_MARKS + 1]));
    assert!(!marked(
        vec![letter(1.0, 1.0); MOST_LETTERS + 1],
        Vec::new()
    ));
}
