use std::cmp::Reverse;

use super::claim::{FEWEST_LINES, Seen};
use super::reach::Graphs;
use super::words::wording;
use super::{Drawing, LineKind, LineProof, LineQuestion};
use crate::question::{FEWEST_OPTIONS, Language, MOST_OPTIONS, arranged};

/// A question that could be asked, by the places of its parts.
struct Candidate {
    kind: LineKind,
    from: usize,
    other: usize,
    right: usize,
    wrong: Vec<usize>,
    lines: usize,
}

impl Candidate {
    fn found(seen: &Seen, kind: LineKind, other: usize, parts: usize) -> Option<Self> {
        let said =
            |right| (0..parts).filter(move |&at| seen.verdict(kind, other, at) == Some(right));
        let (lines, Reverse(right)) = said(true)
            .filter_map(|at| Some((seen.lines(kind, other, at)?, Reverse(at))))
            .filter(|&(lines, _)| lines >= FEWEST_LINES)
            .max()?;
        let mut wrong: Vec<usize> = said(false)
            .filter(|&at| seen.tempting(kind, other, at))
            .collect();
        wrong.sort_by_key(|&at| (Reverse(seen.far(at)), at));
        wrong.truncate(MOST_OPTIONS - 1);
        (wrong.len() + 1 >= FEWEST_OPTIONS).then_some(Self {
            kind,
            from: seen.from,
            other,
            right,
            wrong,
            lines,
        })
    }

    /// The part that the question turns on.
    fn turns_on(&self) -> usize {
        match self.kind {
            LineKind::Way => self.right,
            LineKind::Fails | LineKind::Still => self.other,
        }
    }
}

/// Every question of a drawing, the ones with most options and longest ways
/// first.
fn candidates(drawing: &Drawing, graphs: &Graphs) -> Vec<Candidate> {
    let parts = drawing.parts().len();
    let kinds = [LineKind::Fails, LineKind::Still, LineKind::Way];
    let mut found = Vec::new();
    for from in 0..parts {
        let seen = Seen::from(drawing, graphs, from);
        for other in 0..parts {
            found.extend(
                kinds
                    .iter()
                    .filter_map(|&kind| Candidate::found(&seen, kind, other, parts)),
            );
        }
    }
    found.sort_by_key(|one| {
        (
            Reverse(one.wrong.len()),
            Reverse(one.lines),
            one.from,
            one.other,
        )
    });
    found
}

/// One of each kind at most, no two turning on one part or with one answer.
fn taken(found: Vec<Candidate>) -> Vec<Candidate> {
    let mut taken: Vec<Candidate> = Vec::new();
    for kind in [LineKind::Fails, LineKind::Still, LineKind::Way] {
        let next = found.iter().position(|one| {
            let new =
                |other: &Candidate| other.turns_on() != one.turns_on() && other.right != one.right;
            one.kind == kind && taken.iter().all(new)
        });
        if let Some(at) = next {
            let one = &found[at];
            taken.push(Candidate {
                wrong: one.wrong.clone(),
                ..*one
            });
        }
    }
    taken
}

fn worded(
    drawing: &Drawing,
    graphs: &Graphs,
    one: &Candidate,
    language: Language,
    seed: u64,
) -> LineQuestion {
    let name = |at: usize| drawing.parts()[at].name.clone();
    let (from, other) = (name(one.from), name(one.other));
    let wording = wording(language, one.kind, [&from, &other], graphs.arrows);
    let answers = [&[one.right][..], &one.wrong].concat();
    let named = answers.into_iter().map(|at| (name(at), at)).collect();
    let (arranged, right) = arranged(named, seed, &wording, |one: &(String, usize)| &one.0);
    let (options, places): (Vec<String>, Vec<usize>) = arranged.into_iter().unzip();
    let seen = Seen::from(drawing, graphs, one.from);
    let ways = places.iter().map(|&at| {
        let (to, cut) = seen.shown(one.kind, one.other, at, at == one.right);
        let way = seen.way(to, cut).unwrap_or_default();
        way.into_iter().map(name).collect()
    });
    LineQuestion {
        kind: one.kind,
        wording,
        right,
        options,
        proof: LineProof {
            from,
            other,
            ways: ways.collect(),
        },
    }
}

impl Drawing {
    /// Few questions that need two lines followed, always the same for one
    /// drawing; the seed only orders their options.
    pub fn questions(&self, language: Language, seed: u64) -> Vec<LineQuestion> {
        if self.loose() {
            return Vec::new();
        }
        let graphs = Graphs::of(self);
        let taken = taken(candidates(self, &graphs));
        let worded = taken.iter().map(|one| {
            let question = worded(self, &graphs, one, language, seed);
            self.must_follow(&question);
            question
        });
        worded.collect()
    }
}
