use gateway_pdf::{Mark, MarkKind, Marked};

use crate::area::Area;
use crate::lines::{Line, lines};

/// The share of a page from which a picture covers it.
const COVERS: f32 = 0.8;

/// A page as it is looked at: its lines and its marks in an order of their
/// own, so the order in the file does not matter.
pub(crate) struct Sheet {
    pub(crate) size: (f32, f32),
    pub(crate) lines: Vec<Line>,
    pub(crate) marks: Vec<Mark>,
    /// The page is one picture with text on it.
    pub(crate) scan: bool,
}

impl Sheet {
    pub(crate) fn new(page: &Marked) -> Self {
        let size = (page.size().width, page.size().height);
        let covers = |mark: &Mark| Area::of(&mark.frame).size() > COVERS * size.0 * size.1;
        let picture = |mark: &Mark| mark.kind == MarkKind::Picture && covers(mark);
        let scan = page.marks().iter().any(picture);
        let mut marks: Vec<Mark> = page.marks().to_vec();
        marks.retain(|mark| !covers(mark));
        marks.sort_by(in_reading_order);
        Self {
            size,
            lines: lines(page.letters()),
            marks,
            scan,
        }
    }
}

fn in_reading_order(one: &Mark, other: &Mark) -> std::cmp::Ordering {
    let (a, b) = (Area::of(&one.frame), Area::of(&other.frame));
    a.top
        .total_cmp(&b.top)
        .then(a.left.total_cmp(&b.left))
        .then(a.bottom.total_cmp(&b.bottom))
        .then(a.right.total_cmp(&b.right))
        .then((one.kind as u8).cmp(&(other.kind as u8)))
}
