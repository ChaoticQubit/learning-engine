use super::judge::{Claim, Verdict, arity, comparable, named};
use super::offered::{lure, most_tempting, named_places, strength};
use super::words::{asked, option};
use super::{Deciding, Graph, GraphKind, GraphProof, GraphQuestion, Panel};
use crate::question::{FEWEST_OPTIONS, Language, arranged};

/// The most questions that one figure gives.
const MOST: usize = 4;

const KINDS: [GraphKind; 4] = [
    GraphKind::Against,
    GraphKind::Turned,
    GraphKind::Both,
    GraphKind::Furthest,
];

/// A claim with one right option and the wrong ones to offer beside it.
struct Candidate {
    series: Vec<usize>,
    /// The right option first.
    options: Vec<Vec<usize>>,
    /// Candidates of one kind and panel are told apart by this, larger better.
    worth: (usize, f64),
}

impl Graph {
    /// At most four questions, at most one of a kind for a panel, the same each
    /// time. Every panel gives its first before any gives a second. The seed
    /// only orders the options of each.
    pub fn questions(&self, language: Language, seed: u64) -> Vec<GraphQuestion> {
        let mut found: Vec<(usize, GraphQuestion)> = Vec::new();
        for panel in in_order(self) {
            let of_panel = KINDS.iter().filter_map(|&kind| {
                let best = best(panel, kind)?;
                Some(worded(self, (panel, kind), best, (language, seed)))
            });
            found.extend(of_panel.enumerate());
        }
        found.sort_by_key(|(round, _)| *round);
        let mut kept: Vec<GraphQuestion> = Vec::new();
        for (_, question) in found {
            if kept.iter().all(|one| one.wording != question.wording) {
                self.must_follow(&question);
                kept.push(question);
            }
        }
        kept.truncate(MOST);
        kept
    }
}

/// The panels that may be asked about, by their titles and names, as a graph
/// holds them in the order of the reply.
fn in_order(graph: &Graph) -> Vec<&Panel> {
    let panels = graph.panels().iter().filter(|panel| comparable(panel));
    let mut panels: Vec<&Panel> = panels.collect();
    panels.sort_by_cached_key(|panel| {
        let names = panel.series().iter().map(|one| one.name.as_str());
        (panel.title(), names.collect::<Vec<_>>())
    });
    panels
}

/// The first in the order of the names among those that are worth the most.
fn best(panel: &Panel, kind: GraphKind) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    for series in tuples(panel.series().len(), arity(kind)) {
        let claim = Claim {
            panel,
            kind,
            series: &series,
        };
        let Some(one) = candidate(&claim) else {
            continue;
        };
        if best.as_ref().is_none_or(|held| one.worth > held.worth) {
            best = Some(one);
        }
    }
    best
}

/// Every choice of `size` different series out of `of`, in order.
fn tuples(of: usize, size: usize) -> impl Iterator<Item = Vec<usize>> {
    let all = (0..size).fold(vec![Vec::new()], |held, _| {
        let longer = held.into_iter().flat_map(|one: Vec<usize>| {
            let free = (0..of).filter(|next| !one.contains(next));
            let grown = free.map(|next| [one.as_slice(), &[next]].concat());
            grown.collect::<Vec<_>>()
        });
        longer.collect()
    });
    all.into_iter()
}

fn choices(claim: &Claim) -> Vec<Vec<usize>> {
    if claim.kind == GraphKind::Against {
        let steps = claim.panel.steps().iter();
        steps.map(|&(from, to)| vec![from, to]).collect()
    } else {
        (0..claim.panel.places().len()).map(|at| vec![at]).collect()
    }
}

fn candidate(claim: &Claim) -> Option<Candidate> {
    let (mut right, mut wrong) = (Vec::new(), Vec::new());
    for choice in choices(claim) {
        match claim.verdict(&choice) {
            Verdict::Right => right.push(choice),
            Verdict::Wrong => wrong.push(choice),
            Verdict::Unsure => {}
        }
    }
    let strength = |choice: &Vec<usize>| strength(claim, choice);
    let named = |choice: &[usize]| named_places(claim.panel, choice);
    let right = right.into_iter().max_by(|a, b| {
        strength(a)
            .total_cmp(&strength(b))
            .then(named(b).cmp(&named(a)))
    })?;
    let mut wrong = most_tempting(claim, &right, wrong)?;
    if wrong.len() + 1 < FEWEST_OPTIONS {
        return None;
    }
    let tempting = wrong
        .iter()
        .filter(|one| lure(claim, one, &right).0)
        .count();
    let worth = (tempting, strength(&right));
    let mut options = vec![right];
    options.append(&mut wrong);
    Some(Candidate {
        series: claim.series.to_vec(),
        options,
        worth,
    })
}

fn worded(
    graph: &Graph,
    (panel, kind): (&Panel, GraphKind),
    candidate: Candidate,
    (language, seed): (Language, u64),
) -> GraphQuestion {
    let series = candidate.series.iter();
    let names: Vec<&str> = series.map(|&at| panel.series()[at].name.as_str()).collect();
    let wording = asked(language, kind, &names, named(graph, panel));
    let offered = candidate
        .options
        .into_iter()
        .map(|choice| (option(language, &named_places(panel, &choice)), choice));
    let (offered, right) = arranged(offered.collect(), seed, &wording, |one| &one.0);
    let (options, choices): (Vec<String>, Vec<Vec<usize>>) = offered.into_iter().unzip();
    GraphQuestion {
        kind,
        wording,
        proof: proof(panel, &candidate.series, &choices),
        options,
        right,
    }
}

fn proof(panel: &Panel, series: &[usize], choices: &[Vec<usize>]) -> GraphProof {
    let series: Vec<_> = series.iter().map(|&at| &panel.series()[at]).collect();
    let place = |&at: &usize| panel.places()[at].clone();
    let places = choices.iter().map(|one| one.iter().map(place).collect());
    let mut used: Vec<usize> = choices.concat();
    used.sort_unstable();
    used.dedup();
    let values = series.iter().flat_map(|one| {
        used.iter().filter_map(|at| {
            Some(Deciding {
                series: one.name.clone(),
                place: place(at),
                value: one.values[*at]?,
            })
        })
    });
    GraphProof {
        panel: panel.title().to_owned(),
        series: series.iter().map(|one| one.name.clone()).collect(),
        places: places.collect(),
        values: values.collect(),
    }
}
