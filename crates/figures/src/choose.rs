use crate::area::Area;
use crate::band::Side;
use crate::grow::{Offer, offer};
use crate::layout::Layout;
use crate::words::Kind;
use crate::work::Work;

/// The share of one frame in another from which they are in each other's way.
const CLASH: f32 = 0.05;
/// What the side that the book does not use costs, in points of distance.
const UNUSUAL: f32 = 60.0;

/// On which side of its caption a figure and a table usually stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sides {
    pub(crate) figures: Option<Side>,
    pub(crate) tables: Option<Side>,
}

impl Sides {
    fn of(&self, kind: Kind) -> Option<Side> {
        match kind {
            Kind::Figure => self.figures,
            Kind::Table => self.tables,
        }
    }
}

pub(crate) fn offers(layout: &Layout, work: &Work) -> Vec<Offer> {
    let captions = 0..layout.captions.len();
    let both = captions.flat_map(|at| [(at, Side::Above), (at, Side::Below)]);
    both.filter_map(|(at, side)| offer(layout, at, side, &[], work))
        .collect()
}

pub(crate) fn clash(one: &Area, other: &Area) -> bool {
    one.share_in(other) > CLASH || other.share_in(one) > CLASH
}

/// Gives each caption at most one frame, the nearest first, and no two frames
/// in each other's way.
pub(crate) fn choose(
    layout: &Layout,
    offers: &[Offer],
    sides: Sides,
    held: &[Area],
    work: &Work,
) -> Vec<Offer> {
    let cost = |one: &Offer| {
        let usual = sides.of(layout.captions[one.caption].kind);
        let unusual = usual.is_some_and(|usual| usual != one.side);
        one.gap + if unusual { UNUSUAL } else { 0.0 }
    };
    let mut open = offers.to_vec();
    let mut chosen: Vec<Offer> = Vec::new();
    while !open.is_empty() && work.spend(open.len() * 8) {
        open.sort_by(|a, b| cost(b).total_cmp(&cost(a)));
        let Some(best) = open.pop() else { break };
        if chosen.iter().any(|one| one.caption == best.caption) {
            continue;
        }
        let frames = chosen.iter().map(|one| one.frame);
        let frames: Vec<Area> = frames.chain(held.iter().copied()).collect();
        let free = |one: &Offer| !frames.iter().any(|frame| clash(&one.frame, frame));
        if free(&best) {
            chosen.push(best);
        } else {
            let again = offer(layout, best.caption, best.side, &frames, work);
            open.extend(again.filter(free));
        }
    }
    chosen.sort_by_key(|one| one.caption);
    chosen
}
