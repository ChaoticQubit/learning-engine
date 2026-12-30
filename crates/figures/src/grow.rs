use crate::area::Area;
use crate::band::{Band, Side};
use crate::layout::Layout;
use crate::limits::LEAST_SIDE;
use crate::words::Kind;
use crate::work::Work;

const LEAST_WIDTH: f32 = 40.0;
const LEAST_WORDED_HEIGHT: f32 = 24.0;
/// A frame found from words alone counts as this much farther away.
const WORDED_FARTHER: f32 = 40.0;

/// What a caption would name if its figure stood on one side of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Offer {
    pub(crate) caption: usize,
    pub(crate) side: Side,
    pub(crate) gap: f32,
    pub(crate) frame: Area,
}

/// How far from the frame a part or a label still belongs to it.
#[derive(Clone, Copy)]
struct Reach {
    across: f32,
    down: f32,
}

const PART: Reach = Reach {
    across: 40.0,
    down: 80.0,
};
const LABEL: Reach = Reach {
    across: 16.0,
    down: 16.0,
};
/// A cell in a row of a table that is words only, however far across.
const CELL: Reach = Reach {
    across: f32::INFINITY,
    down: 0.0,
};

pub(crate) fn offer(
    layout: &Layout,
    at: usize,
    side: Side,
    taken: &[Area],
    work: &Work,
) -> Option<Offer> {
    let band = Band::new(layout, at, side, taken, work)?;
    let own = layout.captions[at].area;
    let (frame, drawn) = if layout.scan {
        (crate::scan::empty_room(&band, &own, layout.size)?, true)
    } else {
        grown(layout, at, &band, work)?
    };
    let gap = frame.apart(&own).1;
    let gap = match (layout.scan, drawn) {
        (true, _) => 0.0,
        (false, true) => gap,
        (false, false) => gap + WORDED_FARTHER,
    };
    Some(Offer {
        caption: at,
        side,
        gap,
        frame,
    })
}

/// The frame grown from the drawing next to the caption, and whether there is
/// a drawing at all: a table may be words only.
fn grown(layout: &Layout, at: usize, band: &Band<'_>, work: &Work) -> Option<(Area, bool)> {
    let caption = &layout.captions[at];
    let own = caption.area;
    let fits = |area: &&Area| area.share_in(&band.area) > 0.8 && band.clear(area);
    let islands = &layout.parts(caption.kind).islands;
    if !work.spend(islands.len() + layout.labels.len()) {
        return None;
    }
    let mut parts: Vec<Area> = islands.iter().filter(fits).copied().collect();
    let mut labels: Vec<Area> = layout.labels.iter().filter(fits).copied().collect();
    let drawn = nearest(
        &own,
        parts
            .iter()
            .filter(|area| area.width().max(area.height()) > LEAST_SIDE),
    );
    let (mut frame, drawn) = match drawn {
        Some(first) => (first, true),
        None if caption.kind == Kind::Table => (nearest(&own, labels.iter())?, false),
        None => return None,
    };
    loop {
        let before = frame;
        if !work.spend(parts.len() + labels.len()) {
            return None;
        }
        parts.retain(|area| !settled(&mut frame, area, PART, band));
        labels.retain(|area| {
            let near = settled(&mut frame, area, LABEL, band);
            !near && (drawn || !settled(&mut frame, area, CELL, band))
        });
        if frame == before {
            break;
        }
    }
    large(&frame, drawn).then_some((frame, drawn))
}

fn large(frame: &Area, drawn: bool) -> bool {
    let least = if drawn {
        LEAST_SIDE
    } else {
        LEAST_WORDED_HEIGHT
    };
    frame.width() >= LEAST_WIDTH && frame.height() >= least
}

/// The one that stands under or over the caption and nearest to it.
fn nearest<'a>(own: &Area, areas: impl Iterator<Item = &'a Area>) -> Option<Area> {
    let under = areas.filter(|area| {
        let line = area.width() < 1.0 && area.left > own.left && area.right < own.right;
        area.shared(own) > 0.0 || line
    });
    under
        .min_by(|a, b| a.apart(own).1.total_cmp(&b.apart(own).1))
        .copied()
}

/// Takes a near area into the frame. `false` if it is too far for now. A frame
/// only grows, so an area that would take text in once always will.
fn settled(frame: &mut Area, area: &Area, reach: Reach, band: &Band<'_>) -> bool {
    let (across, down) = area.apart(frame);
    let line = area.height() < 3.0 && down > 6.0;
    let aligned = (area.left - frame.left).abs() < 6.0 && (area.right - frame.right).abs() < 6.0;
    let near = across <= reach.across && down <= reach.down && (!line || aligned);
    let whole = frame.union(*area);
    if near && whole != *frame && band.clear(&whole) {
        *frame = whole;
    }
    near
}
