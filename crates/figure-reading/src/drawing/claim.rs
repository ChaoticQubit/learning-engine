use super::reach::{Graphs, Tree};
use super::{Drawing, LineKind};

pub(super) const FEWEST_LINES: usize = 2;

/// What can be said of an option when a drawing is looked at from one part.
pub(super) struct Seen<'a> {
    drawing: &'a Drawing,
    pub(super) from: usize,
    sure: Vec<Tree>,
    possible: Vec<Tree>,
}

impl<'a> Seen<'a> {
    pub(super) fn from(drawing: &'a Drawing, graphs: &Graphs, from: usize) -> Self {
        let cuts = || (0..drawing.parts().len()).map(Some).chain([None]);
        let trees =
            |edges: &[Vec<usize>]| cuts().map(|cut| Tree::search(edges, from, cut)).collect();
        Self {
            drawing,
            from,
            sure: trees(&graphs.sure),
            possible: trees(&graphs.possible),
        }
    }

    fn whole(trees: &[Tree]) -> &Tree {
        &trees[trees.len() - 1]
    }

    /// Whether an option may be named at all. A part that stands twice is not
    /// named, and a part that holds others is never taken away.
    fn allowed(&self, kind: LineKind, other: usize, option: usize) -> bool {
        let parts = self.drawing.parts();
        let cut = if kind == LineKind::Way { option } else { other };
        let holds = self.drawing.inside().iter().any(|held| held.outer == cut);
        let named = [self.from, other, option];
        let apart = self.from != other && self.from != option && other != option;
        apart && !holds && named.iter().all(|&at| !parts[at].twice)
    }

    fn lost(&self, cut: usize, part: usize) -> bool {
        Self::whole(&self.sure).depth(part).is_some() && self.possible[cut].depth(part).is_none()
    }

    /// `Some(true)` for an option that certainly answers the question,
    /// `Some(false)` for one that certainly does not.
    pub(super) fn verdict(&self, kind: LineKind, other: usize, option: usize) -> Option<bool> {
        if !self.allowed(kind, other, option) {
            return None;
        }
        let kept = |cut: usize, part: usize| self.sure[cut].depth(part).is_some();
        let (yes, no) = match kind {
            LineKind::Fails => (self.lost(other, option), kept(other, option)),
            LineKind::Still => (kept(other, option), self.lost(other, option)),
            LineKind::Way => {
                let met = Self::whole(&self.sure).depth(option).is_some();
                (self.lost(option, other), met && kept(option, other))
            }
        };
        (yes || no).then_some(yes)
    }

    /// The fewest lines that anybody could follow to see the answer.
    pub(super) fn lines(&self, kind: LineKind, other: usize, option: usize) -> Option<usize> {
        match kind {
            LineKind::Fails => Self::whole(&self.possible).depth(option),
            LineKind::Still => self.possible[other].depth(option),
            LineKind::Way => Self::whole(&self.possible).depth(other),
        }
    }

    /// The way that shows why an option is right or wrong: to the option, or
    /// for a question about ways to their goal, around the part taken away.
    pub(super) fn shown(
        &self,
        kind: LineKind,
        other: usize,
        option: usize,
        right: bool,
    ) -> (usize, Option<usize>) {
        match kind {
            LineKind::Fails => (option, (!right).then_some(other)),
            LineKind::Still => (option, right.then_some(other)),
            LineKind::Way => (other, (!right).then_some(option)),
        }
    }

    /// Whether an option is worth offering beside the right one. A part that
    /// is only reached through the goal is no part of any way to it.
    pub(super) fn tempting(&self, kind: LineKind, other: usize, option: usize) -> bool {
        kind != LineKind::Way || self.sure[other].depth(option).is_some()
    }

    /// How far an option is from the start at the least, 0 for none.
    pub(super) fn far(&self, option: usize) -> usize {
        Self::whole(&self.possible).depth(option).unwrap_or(0)
    }

    pub(super) fn way(&self, to: usize, cut: Option<usize>) -> Option<Vec<usize>> {
        let at = cut.unwrap_or(self.sure.len() - 1);
        self.sure[at].way(to)
    }
}
