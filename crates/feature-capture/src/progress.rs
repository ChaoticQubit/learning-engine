use std::time::Duration;

use serde::{Deserialize, Serialize};

/// All that a job needs to go on after a stop. It holds numbers only, never a
/// word of the book. A field that an older version did not save has its default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Progress {
    /// `None` until the video was looked through for still pages.
    pub(crate) moments: Option<Vec<Moment>>,
    /// How many pages of the video are kept, in the order of `units`.
    pub(crate) done: u32,
}

/// A moment in which a page lay still.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Moment {
    pub(crate) at: Duration,
    pub(crate) sharpness: f32,
    pub(crate) stretch: u32,
    /// `None` until the moment was read.
    pub(crate) seen: Option<Seen>,
}

/// What reading one moment gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Seen {
    pub(crate) page: Option<u32>,
    /// How many words of the page were read.
    pub(crate) matched: u32,
    /// More than one page fits.
    pub(crate) several: bool,
}

/// What one page of the video is made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Page { page: u32, moments: Vec<usize> },
    Unknown { several: bool },
}

/// The pages of a video in the order they were first seen: each page of the
/// book once, and each still stretch in which no page of it was found.
pub(crate) fn units(moments: &[Moment]) -> Vec<Unit> {
    let known = |stretch| {
        let of_stretch = moments.iter().filter(move |m| m.stretch == stretch);
        of_stretch.filter_map(|m| m.seen).collect::<Vec<Seen>>()
    };
    let mut units: Vec<Unit> = Vec::new();
    let mut unknown = None;
    for (at, moment) in moments.iter().enumerate() {
        match moment.seen.and_then(|seen| seen.page) {
            Some(page) => add(&mut units, page, at),
            None if unknown == Some(moment.stretch) => {}
            None => {
                let seen = known(moment.stretch);
                if seen.iter().all(|seen| seen.page.is_none()) {
                    unknown = Some(moment.stretch);
                    let several = seen.iter().any(|seen| seen.several);
                    units.push(Unit::Unknown { several });
                }
            }
        }
    }
    units
}

fn add(units: &mut Vec<Unit>, page: u32, at: usize) {
    let known = units.iter_mut().find_map(|unit| match unit {
        Unit::Page {
            page: other,
            moments,
        } if *other == page => Some(moments),
        _ => None,
    });
    match known {
        Some(moments) => moments.push(at),
        None => units.push(Unit::Page {
            page,
            moments: vec![at],
        }),
    }
}
