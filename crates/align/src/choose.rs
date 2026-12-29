use std::cmp::Reverse;

use crate::found::{Found, PageMatch};
use crate::passage::Heard;

/// Pages the index puts first that are looked at letter by letter.
const CANDIDATES: usize = 5;
/// With pages that tie for the last of these places, still no more than this.
const MOST_CANDIDATES: usize = 32;
/// A page that the index scores below this share of the first is not one.
const WORTH_A_LOOK: f64 = 0.3;
const LEAST_SAME: usize = 20;
/// The share of the reading's letters that a page must hold to fit it.
const LEAST_SHARE: f64 = 0.4;
const LEAST_LEAD: usize = 4;

/// A candidate with the number of letters of the reading that it holds: the
/// pages from `first` to `end`, of which `page` holds the most.
pub(crate) struct Judged {
    pub(crate) page: u32,
    pub(crate) first: u32,
    pub(crate) end: u32,
    pub(crate) same: usize,
    pub(crate) heard: Vec<Heard>,
}

pub(crate) fn candidates(ranked: &[(u32, f64)], last: Option<u32>, count: u32) -> Vec<u32> {
    let first = ranked.first().map_or(0.0, |&(_, score)| score);
    let last_place = ranked.get(CANDIDATES - 1).map_or(0.0, |&(_, score)| score);
    let least = last_place.max(first * WORTH_A_LOOK);
    let likely = ranked.iter().take(MOST_CANDIDATES);
    let likely = likely.filter(|&&(_, score)| score >= least);
    let mut pages: Vec<u32> = likely.map(|&(page, _)| page).collect();
    let near = last.into_iter().filter(|&page| page < count);
    pages.extend(near.flat_map(|page| page.saturating_sub(1)..count.min(page + 2)));
    pages.sort_unstable();
    pages.dedup();
    pages
}

pub(crate) fn decide(mut judged: Vec<Judged>, read: usize, last: Option<u32>) -> Found {
    let Some(best) = judged.iter().map(|judged| judged.same).max() else {
        return Found::NoneFits;
    };
    if best < LEAST_SAME || (best as f64) < read as f64 * LEAST_SHARE {
        return Found::NoneFits;
    }
    let lead = LEAST_LEAD.max(best / 100);
    judged.retain(|other| other.same + lead > best);
    let mut judged = apart(judged);
    judged.sort_by(|a, b| b.same.cmp(&a.same).then(a.page.cmp(&b.page)));
    let is_near = |page: u32| last.is_some_and(|last| page.abs_diff(last) <= 1);
    let mut near = judged.iter().filter(|j| j.same == best && is_near(j.page));
    let alone = match (near.next(), near.next()) {
        (Some(only), None) => Some(only.page),
        _ => None,
    };
    if let Some(page) = alone {
        judged.retain(|other| other.page == page);
    }
    let found = |judged: Judged| {
        let share = judged.same as f64 / read as f64;
        PageMatch::new(judged.page, judged.first, share, judged.heard)
    };
    let mut matches: Vec<PageMatch> = judged.into_iter().map(found).collect();
    match matches.len() {
        1 => matches.pop().map_or(Found::NoneFits, Found::One),
        _ => Found::Several(matches),
    }
}

/// Of candidates that fit equally well and share a page, those that need no more
/// pages than the others, once for each page that holds the most.
fn apart(mut judged: Vec<Judged>) -> Vec<Judged> {
    judged.sort_by_key(|one| (one.end - one.first, Reverse(one.same), one.page));
    let mut kept: Vec<Judged> = Vec::new();
    for next in judged {
        let says_it = |one: &Judged| {
            let shares = one.first < next.end && next.first < one.end;
            let shorter = one.end - one.first < next.end - next.first;
            shares && (shorter || one.page == next.page)
        };
        if !kept.iter().any(says_it) {
            kept.push(next);
        }
    }
    kept
}
