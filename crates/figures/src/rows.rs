use crate::area::Area;
use crate::work::Work;

/// Areas in the order of their tops, to ask for those at one height without
/// looking at the whole page.
#[derive(Debug, Default)]
pub(crate) struct Rows {
    areas: Vec<(Area, usize)>,
    tallest: f32,
}

impl Rows {
    /// Each area keeps its place in the order given here.
    pub(crate) fn new(areas: impl Iterator<Item = Area>) -> Self {
        let mut areas: Vec<(Area, usize)> = areas.zip(0..).collect();
        areas.sort_by(|(a, _), (b, _)| a.top.total_cmp(&b.top).then(a.left.total_cmp(&b.left)));
        let tallest = areas
            .iter()
            .map(|(area, _)| area.height())
            .fold(0.0, f32::max);
        Self { areas, tallest }
    }

    /// All areas that reach into these heights, and some that may not. None
    /// once the work of the page is used up.
    pub(crate) fn within(&self, top: f32, bottom: f32, work: &Work) -> &[(Area, usize)] {
        let tallest = self.tallest;
        let first = self
            .areas
            .partition_point(|(area, _)| area.top < top - tallest);
        let end = self.areas.partition_point(|(area, _)| area.top <= bottom);
        let found = &self.areas[first..end.max(first)];
        if work.spend(found.len() + 1) {
            found
        } else {
            &[]
        }
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = &Area> {
        self.areas.iter().map(|(area, _)| area)
    }
}
