use crate::area::Area;
use crate::layout::Layout;
use crate::work::Work;

const LEAST_WIDTH: f32 = 60.0;
const LEAST_HEIGHT: f32 = 50.0;
/// The share of running text from which an island is no picture.
const MOSTLY_TEXT: f32 = 0.25;
/// The share of an island inside a frame from which it belongs to that figure.
const FRAMED: f32 = 0.3;

/// The drawings and pictures of a page that are large enough to be one.
pub(crate) fn pictures(layout: &Layout, work: &Work) -> Vec<Area> {
    let large = |area: &&Area| area.width() > LEAST_WIDTH && area.height() > LEAST_HEIGHT;
    let worded = |area: &Area| {
        let near = layout.running.within(area.top, area.bottom, work).iter();
        let held: f32 = near
            .map(|(text, _)| text.share_in(area) * text.size())
            .sum();
        held > MOSTLY_TEXT * area.size()
    };
    let islands = layout.figures.islands.iter().filter(large);
    islands.filter(|area| !worded(area)).copied().collect()
}

pub(crate) fn outside(picture: &Area, frames: &[Area]) -> bool {
    !frames.iter().any(|frame| picture.share_in(frame) > FRAMED)
}
