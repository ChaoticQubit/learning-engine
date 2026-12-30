use std::collections::VecDeque;

use super::{Drawing, End, Line, Way};

/// The lines as they certainly lead and as they may lead, over the parts and
/// after them the unnamed ends. Every agreed line of a drawing without any head
/// leads both ways. Among arrows a plain line, like a part drawn inside another
/// or a [`Drawing::possible`] one, only may lead, both ways. No way certainly
/// leads through a part that stands twice.
pub(super) struct Graphs {
    pub(super) sure: Vec<Vec<usize>>,
    pub(super) possible: Vec<Vec<usize>>,
    pub(super) arrows: bool,
}

impl Graphs {
    pub(super) fn of(drawing: &Drawing) -> Self {
        let parts = drawing.parts();
        let arrows = drawing.arrows();
        let nodes = parts.len() + unnamed(drawing);
        let mut graphs = Self {
            sure: vec![Vec::new(); nodes],
            possible: vec![Vec::new(); nodes],
            arrows,
        };
        for &Line { from, to, way } in drawing.lines() {
            join(&mut graphs.possible, from, to, way != Way::One);
            if way != Way::Unmarked || !arrows {
                join(&mut graphs.sure, from, to, way != Way::One);
            }
        }
        for held in drawing.inside() {
            join(&mut graphs.possible, held.inner, held.outer, true);
        }
        for line in drawing.possible() {
            let [from, to] = line.ends.map(|end| end.number(parts.len()));
            join(&mut graphs.possible, from, to, true);
        }
        for (part, ends) in parts.iter().zip(&mut graphs.sure) {
            if part.twice {
                ends.clear();
            }
        }
        graphs
    }
}

fn unnamed(drawing: &Drawing) -> usize {
    let ends = drawing.possible().iter().flat_map(|line| line.ends);
    let places = ends.filter_map(|end| match end {
        End::Unnamed(at) => Some(at + 1),
        End::Part(_) => None,
    });
    places.max().unwrap_or(0)
}

fn join(edges: &mut [Vec<usize>], from: usize, to: usize, back: bool) {
    edges[from].push(to);
    if back {
        edges[to].push(from);
    }
}

/// The shortest ways from one part, around the part that is cut.
pub(super) struct Tree {
    depth: Vec<Option<usize>>,
    before: Vec<usize>,
}

impl Tree {
    pub(super) fn search(edges: &[Vec<usize>], from: usize, cut: Option<usize>) -> Self {
        let mut tree = Self {
            depth: vec![None; edges.len()],
            before: vec![from; edges.len()],
        };
        tree.depth[from] = Some(0);
        let mut next = VecDeque::from([(from, 0)]);
        while let Some((at, depth)) = next.pop_front() {
            let new = edges[at]
                .iter()
                .filter(|&&to| Some(to) != cut && tree.first_met(to, at, depth + 1));
            next.extend(new.map(|&to| (to, depth + 1)));
        }
        tree
    }

    fn first_met(&mut self, to: usize, before: usize, depth: usize) -> bool {
        if self.depth[to].is_some() {
            return false;
        }
        self.depth[to] = Some(depth);
        self.before[to] = before;
        true
    }

    pub(super) fn depth(&self, to: usize) -> Option<usize> {
        self.depth[to]
    }

    /// The parts of a shortest way, both ends included.
    pub(super) fn way(&self, to: usize) -> Option<Vec<usize>> {
        let mut at = to;
        let mut way = vec![to];
        for _ in 0..self.depth[to]? {
            at = self.before[at];
            way.push(at);
        }
        way.reverse();
        Some(way)
    }
}
