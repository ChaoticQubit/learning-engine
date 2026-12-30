//! Figures of a page that lies on its side.

use gateway_pdf::{Mark, MarkKind};

use crate::frames::{beside_a_sideways_figure, book};
use crate::grows::{drawing, paragraph};
use crate::hand::{frame, page, written};

#[test]
fn a_caption_that_runs_up_the_page_gets_the_drawing_beside_it() {
    let found = book(&[beside_a_sideways_figure(Vec::new())]);
    assert_eq!(found.figures.len(), 1);
    assert_eq!(found.figures[0].frame, frame(300.0, 450.0, 380.0, 600.0));
    assert_eq!(found.figures[0].caption, "Figure 3. Pumps");
}

#[test]
fn a_picture_without_a_caption_is_listed_apart() {
    let picture = Mark {
        kind: MarkKind::Picture,
        frame: frame(100.0, 400.0, 300.0, 500.0),
    };
    let captioned = written("Figure 1. Two tanks", 100.0, 250.0, 9.0);
    let letters = vec![captioned, paragraph(290.0, 3)];
    let marks = [drawing(160.0), vec![picture]].concat();
    let found = book(&[page(letters, marks)]);
    assert_eq!(found.figures.len(), 1);
    let loose: Vec<_> = found.loose.iter().map(|one| one.frame).collect();
    assert_eq!(loose, [picture.frame]);
}
