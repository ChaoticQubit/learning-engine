use super::judge::Claim;
use super::words::option;
use super::{GraphKind, Panel};
use crate::question::{Language, MOST_OPTIONS, read_as};

pub(super) fn named_places<'a>(panel: &'a Panel, choice: &[usize]) -> Vec<&'a str> {
    let place = |&at: &usize| panel.places()[at].as_str();
    choice.iter().map(place).collect()
}

/// How an option reads, without the difference of capitals.
fn text(panel: &Panel, choice: &[usize]) -> String {
    read_as(&option(Language::English, &named_places(panel, choice)))
}

fn middle(claim: &Claim, series: usize, at: usize) -> f64 {
    claim.value(series, at).map_or(0.0, |value| value.middle())
}

/// How far the values of a right option are from saying nothing.
pub(super) fn strength(claim: &Claim, option: &[usize]) -> f64 {
    let (from, to) = (option[0], option[option.len() - 1]);
    let above = |one, other| middle(claim, one, from) - middle(claim, other, from);
    match claim.kind {
        GraphKind::Against => middle(claim, 0, from) - middle(claim, 0, to),
        GraphKind::Both => above(0, 1).min(above(2, 0)),
        GraphKind::Turned => above(1, 0),
        GraphKind::Furthest => above(0, 1).abs(),
    }
}

/// The wrong options to offer, up to three, none of which reads like another or
/// like the right one: those that the claim needs, then the most tempting. None
/// when a needed one is missing.
pub(super) fn most_tempting(
    claim: &Claim,
    right: &[usize],
    mut wrong: Vec<Vec<usize>>,
) -> Option<Vec<Vec<usize>>> {
    let named = |choice: &[usize]| named_places(claim.panel, choice);
    wrong.sort_by(|a, b| {
        let (first, second) = (lure(claim, a, right), lure(claim, b, right));
        let tempting = second.0.cmp(&first.0).then(second.1.total_cmp(&first.1));
        tempting.then_with(|| named(a).cmp(&named(b)))
    });
    let mut read = vec![text(claim.panel, right)];
    wrong.retain(|choice| {
        let one = text(claim.panel, choice);
        let new = !read.contains(&one);
        read.push(one);
        new
    });
    let needed = claim.needed(&wrong)?;
    let mut numbered: Vec<_> = wrong.into_iter().enumerate().collect();
    numbered.sort_by_key(|(at, _)| !needed.contains(at));
    let taken = numbered.into_iter().take(MOST_OPTIONS - 1);
    Some(taken.map(|(_, one)| one).collect())
}

/// The steps between two steps. Places that not every series holds have no sure
/// order, so nothing is counted over them.
fn between(panel: &Panel, one: &[usize], other: &[usize]) -> usize {
    let number = |step: &[usize]| {
        let mut steps = panel.steps().iter();
        steps.position(|&(from, _)| from == step[0]).unwrap_or(0)
    };
    number(one).abs_diff(number(other))
}

/// How easily a wrong option is taken for the right one: whether part of the
/// claim holds there, and then the larger number.
pub(super) fn lure(claim: &Claim, option: &[usize], right: &[usize]) -> (bool, f64) {
    let (from, to) = (option[0], option[option.len() - 1]);
    let over = |one, more, other, less| {
        let pair = claim.value(one, more).zip(claim.value(other, less));
        pair.is_some_and(|(more, less)| claim.panel.over(more, less))
    };
    match claim.kind {
        GraphKind::Against => {
            let near = between(claim.panel, option, right) as f64;
            (over(1, to, 1, from), -near)
        }
        GraphKind::Both => (over(0, from, 1, from) || over(2, from, 0, from), 0.0),
        GraphKind::Turned => (false, -strength_of_usual(claim, from)),
        GraphKind::Furthest => (false, strength(claim, option)),
    }
}

fn strength_of_usual(claim: &Claim, at: usize) -> f64 {
    middle(claim, 0, at) - middle(claim, 1, at)
}
