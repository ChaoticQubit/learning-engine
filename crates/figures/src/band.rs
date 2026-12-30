use crate::area::Area;
use crate::layout::Layout;
use crate::words::Kind;
use crate::work::Work;

/// The share of a line of text that a frame may cover: text can run around a
/// round figure.
const OVERLAP: f32 = 0.35;
const LEAST_BAND: f32 = 12.0;
const NOTE_LINES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The figure stands above its caption.
    Above,
    Below,
}

/// The room between a caption and what stops its figure on one side, and what
/// stops a frame inside it.
pub(crate) struct Band<'a> {
    pub(crate) area: Area,
    text: &'a crate::rows::Rows,
    /// Lines that explain a table do not stop it.
    note: Vec<Area>,
    /// Other captions and frames already given.
    held: Vec<Area>,
    work: &'a Work,
}

impl<'a> Band<'a> {
    pub(crate) fn new(
        layout: &'a Layout,
        at: usize,
        side: Side,
        taken: &[Area],
        work: &'a Work,
    ) -> Option<Self> {
        let caption = &layout.captions[at];
        let own = caption.area;
        let parts = layout.parts(caption.kind);
        let table = caption.kind == Kind::Table && side == Side::Below;
        let others = layout.captions.iter().enumerate();
        let others: Vec<Area> = others
            .filter(|&(other, _)| other != at)
            .map(|(_, other)| other.area)
            .collect();
        let mut band = Self {
            area: own,
            text: &parts.text,
            note: if table {
                note(layout, &own, work)
            } else {
                Vec::new()
            },
            held: others.iter().chain(taken).copied().collect(),
            work,
        };
        let (left, right) = columns(&own, &others, layout.size.0);
        let limit = band.limit(&own, side, layout.size.1);
        band.area = match side {
            Side::Above => Area::new(left, limit - 2.0, right, own.top + 2.0),
            Side::Below => Area::new(left, own.bottom - 2.0, right, limit + 2.0),
        };
        (band.area.height() >= LEAST_BAND).then_some(band)
    }

    pub(crate) fn blockers(&self) -> impl Iterator<Item = &Area> {
        let text = self.text.all().filter(|area| !self.note.contains(area));
        text.chain(&self.held)
    }

    /// How far the room goes: to the nearest text on that side of the caption.
    fn limit(&self, own: &Area, side: Side, height: f32) -> f32 {
        let start = if side == Side::Above { 0.0 } else { height };
        if !self.work.spend(self.text.all().count() + self.held.len()) {
            return start;
        }
        let level = self
            .blockers()
            .filter(|area| area.shared(own) >= 0.1 * area.width().min(own.width()));
        level.fold(start, |limit, area| match side {
            Side::Above if area.middle().1 < own.top => limit.max(area.bottom),
            Side::Below if area.middle().1 > own.bottom => limit.min(area.top),
            _ => limit,
        })
    }

    /// Whether a frame of this area would take in no text and no other figure.
    pub(crate) fn clear(&self, area: &Area) -> bool {
        let covered = |blocker: &Area| blocker.share_in(area) > OVERLAP;
        let near = self.text.within(area.top, area.bottom, self.work);
        let text = near.iter().map(|(line, _)| line);
        let text_clear = !text.filter(|line| !self.note.contains(line)).any(covered);
        self.work.spend(self.held.len()) && text_clear && !self.held.iter().any(covered)
    }
}

/// Where the column of the caption ends on each side, next to a caption that
/// stands at the same height.
fn columns(own: &Area, others: &[Area], width: f32) -> (f32, f32) {
    let level = others.iter().filter(|other| {
        other.top < own.bottom && other.bottom > own.top && other.shared(own) == 0.0
    });
    level.fold((0.0, width), |(left, right), other| {
        if other.left > own.right {
            (left, right.min((other.left + own.right) / 2.0))
        } else {
            (left.max((other.right + own.left) / 2.0), right)
        }
    })
}

/// Up to three lines between a caption and its table that explain the table.
fn note(layout: &Layout, own: &Area, work: &Work) -> Vec<Area> {
    let text = &layout.tables.text;
    let mut lines: Vec<Area> = Vec::new();
    let mut edge = own.bottom;
    while lines.len() < NOTE_LINES {
        let near = text.within(edge - 2.0, edge + 9.0, work).iter();
        let next = near.map(|(line, _)| line).find(|line| {
            (-2.0..9.0).contains(&(line.top - edge))
                && line.shared(own) > 0.0
                && !lines.contains(line)
        });
        let Some(&next) = next else { break };
        lines.push(next);
        edge = next.bottom;
    }
    let follows = layout.tables.islands.iter().any(|island| {
        let below = (-2.0..16.0).contains(&(island.top - edge));
        below && island.shared(own) > 0.0 && island.height() > crate::limits::LEAST_SIDE
    });
    if follows { lines } else { Vec::new() }
}
