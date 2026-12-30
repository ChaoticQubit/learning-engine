use gateway_pdf::Marked;

use crate::area::Area;
use crate::band::Side;
use crate::book::Book;
use crate::grow::offer;
use crate::layout::Layout;
use crate::sheet::Sheet;
use crate::words::Kind;
use crate::work::Work;

/// The frame a caption would name if its figure stood on one side of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub kind: Kind,
    pub label: String,
    /// Whether the frame stands above the caption.
    pub above: bool,
    /// How far the frame stands from its caption.
    pub gap: f32,
    pub frame: Area,
}

/// What each caption of one page would name above it and below it, before any
/// choice between them. `body` is the size of running text.
pub fn candidates(page: &Marked, body: f32) -> Vec<Candidate> {
    let work = Work::new();
    let Some(layout) = Layout::new(&Sheet::new(page), &Book::plain(body), &work) else {
        return Vec::new();
    };
    let captions = 0..layout.captions.len();
    let both = captions.flat_map(|at| [(at, Side::Above), (at, Side::Below)]);
    both.filter_map(|(at, side)| offer(&layout, at, side, &[], &work))
        .map(|offer| {
            let caption = &layout.captions[offer.caption];
            Candidate {
                kind: caption.kind,
                label: caption.label.clone(),
                above: offer.side == Side::Above,
                gap: offer.gap,
                frame: offer.frame,
            }
        })
        .collect()
}
