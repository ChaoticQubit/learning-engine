use std::collections::{BTreeMap, BTreeSet};

use super::{DrawingReading, Head, Pair};
use crate::share::{Apart, Share};

/// `twice` says that a reading listed two parts of this name, which are one
/// part here, so that a way through it may not exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub twice: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Only from `from` to `to`.
    One,
    Both,
    /// No head was seen, so the line leads both ways.
    Unmarked,
}

/// A line between two of [`Drawing::parts`], by their places in that list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub from: usize,
    pub to: usize,
    pub way: Way,
}

/// One part drawn inside another, both of which end a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inside {
    pub inner: usize,
    pub outer: usize,
}

/// An end of a line that only may be there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// A place in [`Drawing::parts`].
    Part(usize),
    /// A part that ends no agreed line. It is only counted, as no question may
    /// name it.
    Unnamed(usize),
}

impl End {
    /// The number of the end when the unnamed ones are counted after the
    /// `parts` named ones.
    pub fn number(self, parts: usize) -> usize {
        match self {
            Self::Part(at) => at,
            Self::Unnamed(at) => parts + at,
        }
    }
}

/// A way that may or may not be there: a line that one reading alone saw, one
/// whose heads differ, or a containment of a part that ends
/// only such a line. It has no direction, as it may lead either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Possible {
    pub ends: [End; 2],
}

/// What two readings of a drawing agree on, which only [`Drawing::agreed`]
/// makes. Ask a model twice with [`crate::Request::DRAWING`], then call
/// `Drawing::agreed(DrawingReading::read(first)?, DrawingReading::read(second)?)`.
#[derive(Debug, PartialEq, Eq)]
pub struct Drawing {
    parts: Vec<Part>,
    lines: Vec<Line>,
    inside: Vec<Inside>,
    possible: Vec<Possible>,
    arrows: bool,
    loose: bool,
    share: Share,
}

impl Drawing {
    /// Agrees on the lines that join the same two parts in both readings,
    /// with the same heads. All others that either saw are
    /// [`Drawing::possible`].
    pub fn agreed(first: DrawingReading, second: DrawingReading) -> Result<Self, Apart> {
        let kept = kept_lines(&first, &second);
        let of: BTreeSet<&Pair> = first.lines.keys().chain(second.lines.keys()).collect();
        let share = Share {
            agreed: kept.len(),
            of: of.len(),
        };
        if kept.is_empty() {
            return Err(Apart { share });
        }
        let ends: BTreeSet<&String> = kept.keys().flat_map(|(a, b)| [a, b]).collect();
        let at: BTreeMap<&String, usize> = ends.iter().copied().zip(0..).collect();
        let parts = ends.iter().map(|own| part(&first, &second, own)).collect();
        let lines = kept
            .iter()
            .map(|((a, b), heads)| line(at[a], at[b], heads))
            .collect();
        let inside = first.inside.intersection(&second.inside);
        let possible = doubted(&first, &second, &kept, &at);
        let seen = first.lines.values().chain(second.lines.values());
        let arrows = seen.flatten().any(|head| *head != Head::Plain);
        let inside = inside
            .filter_map(|(inner, outer)| {
                Some(Inside {
                    inner: *at.get(inner)?,
                    outer: *at.get(outer)?,
                })
            })
            .collect();
        Ok(Self {
            parts,
            lines,
            inside,
            possible,
            arrows,
            loose: first.loose || second.loose,
            share,
        })
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    pub fn inside(&self) -> &[Inside] {
        &self.inside
    }

    pub fn possible(&self) -> &[Possible] {
        &self.possible
    }

    /// Whether either reading saw a head on any line. A plain line then only may
    /// lead anywhere.
    pub fn arrows(&self) -> bool {
        self.arrows
    }

    /// Whether either reading saw a line that could not be placed. It may join
    /// any two parts, so that nothing can be asked.
    pub fn loose(&self) -> bool {
        self.loose
    }

    pub fn share(&self) -> Share {
        self.share
    }
}

/// The lines that both readings saw with the same heads.
fn kept_lines<'a>(
    first: &'a DrawingReading,
    second: &DrawingReading,
) -> BTreeMap<&'a Pair, BTreeSet<Head>> {
    let held = first.lines.iter().filter_map(|(pair, mine)| {
        let other = second.lines.get(pair)?;
        (mine == other).then(|| (pair, mine.clone()))
    });
    held.collect()
}

fn part(first: &DrawingReading, second: &DrawingReading, own: &str) -> Part {
    let listed = [first, second].map(|reading| reading.parts.get(own));
    let listed = listed.into_iter().flatten();
    Part {
        name: listed
            .clone()
            .map(|one| &one.name)
            .min()
            .cloned()
            .unwrap_or_default(),
        twice: listed.clone().any(|one| one.twice),
    }
}

/// A plain line beside an arrow may lead either way.
fn line(first: usize, second: usize, heads: &BTreeSet<Head>) -> Line {
    let (from, to, way) = match Vec::from_iter(heads)[..] {
        [Head::ToSecond] => (first, second, Way::One),
        [Head::ToFirst] => (second, first, Way::One),
        _ if heads.contains(&Head::Plain) => (first, second, Way::Unmarked),
        _ => (first, second, Way::Both),
    };
    Line { from, to, way }
}

/// The lines that are not agreed on, and the containments of both readings
/// between their ends and the parts of agreed lines. A box that ends no line
/// joins nothing.
fn doubted(
    first: &DrawingReading,
    second: &DrawingReading,
    kept: &BTreeMap<&Pair, BTreeSet<Head>>,
    at: &BTreeMap<&String, usize>,
) -> Vec<Possible> {
    let seen = first.lines.keys().chain(second.lines.keys());
    let dropped: BTreeSet<&Pair> = seen.filter(|&pair| !kept.contains_key(pair)).collect();
    let loose: BTreeSet<&String> = dropped
        .iter()
        .flat_map(|(a, b)| [a, b])
        .filter(|own| !at.contains_key(own))
        .collect();
    let node = |own| at.contains_key(own) || loose.contains(own);
    let held = first.inside.intersection(&second.inside);
    let beyond =
        held.filter(|(a, b)| (loose.contains(a) || loose.contains(b)) && node(a) && node(b));
    let pairs: BTreeSet<&Pair> = dropped.iter().copied().chain(beyond).collect();
    let mut unnamed: BTreeMap<&String, usize> = BTreeMap::new();
    let mut end = |own| match at.get(own) {
        Some(&place) => End::Part(place),
        None => {
            let next = unnamed.len();
            End::Unnamed(*unnamed.entry(own).or_insert(next))
        }
    };
    pairs
        .into_iter()
        .map(|(a, b)| Possible {
            ends: [end(a), end(b)],
        })
        .collect()
}
