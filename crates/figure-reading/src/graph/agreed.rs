use std::collections::BTreeSet;

use super::{GraphReading, PanelReading, SeriesReading};
use crate::share::{Apart, Share};

/// The part of the range of a panel's values that a step has to be wider than.
const CLEAR: f64 = 0.05;

/// What the two readings give for one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Value {
    low: f64,
    high: f64,
}

impl Value {
    pub fn middle(self) -> f64 {
        f64::midpoint(self.low, self.high)
    }

    /// How far the two readings are apart.
    pub fn spread(self) -> f64 {
        self.high - self.low
    }
}

/// One series, with a value for each of [`Panel::places`] that both read.
#[derive(Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub values: Vec<Option<Value>>,
}

#[derive(Debug, PartialEq)]
pub struct Panel {
    title: String,
    places: Vec<String>,
    series: Vec<Series>,
    steps: Vec<(usize, usize)>,
    clear: f64,
    gathered: bool,
}

impl Panel {
    /// Empty for the panel of the series that have one point each.
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn places(&self) -> &[String] {
        &self.places
    }

    pub fn series(&self) -> &[Series] {
        &self.series
    }

    /// Pairs of places that follow each other among those that every series
    /// holds, and that both readings put in this order.
    pub fn steps(&self) -> &[(usize, usize)] {
        &self.steps
    }

    /// Whether `more` is above `less` by more than a twentieth of the range
    /// of the panel's values and than twice what the readings of the two are
    /// apart.
    pub fn over(&self, more: Value, less: Value) -> bool {
        let unsure = 2.0 * (more.spread() + less.spread());
        more.middle() - less.middle() > self.clear.max(unsure)
    }

    /// Whether this is the panel of the series that had one point each, which
    /// may come from any panel and axis.
    pub(super) fn gathered(&self) -> bool {
        self.gathered
    }

    /// Whether the two values of `more` are further apart than the two of
    /// `less`, by the margin of [`Panel::over`] taken over all four.
    pub(super) fn wider(&self, more: [Value; 2], less: [Value; 2]) -> bool {
        let gap = |[one, other]: [Value; 2]| (one.middle() - other.middle()).abs();
        let unsure: f64 = more.iter().chain(&less).map(|value| value.spread()).sum();
        gap(more) - gap(less) > self.clear.max(2.0 * unsure)
    }
}

/// What two readings of a graph agree on, which only [`Graph::agreed`] makes.
/// Ask a model twice with [`crate::Request::GRAPH`], then call
/// `Graph::agreed(GraphReading::read(first)?, GraphReading::read(second)?)`.
#[derive(Debug, PartialEq)]
pub struct Graph {
    panels: Vec<Panel>,
    share: Share,
}

impl Graph {
    /// Keeps the points that both readings hold. Panels are matched by their
    /// order, as a model titles them anew each time. The share counts the
    /// points whose two values are within a twentieth of the range of the values.
    pub fn agreed(first: GraphReading, second: GraphReading) -> Result<Self, Apart> {
        let pairs = first.panels.iter().zip(&second.panels);
        let panels: Vec<Panel> = pairs.filter_map(|(a, b)| panel(a, b)).collect();
        let share = share(&first, &second, &panels);
        if panels.is_empty() {
            return Err(Apart { share });
        }
        Ok(Self { panels, share })
    }

    pub fn panels(&self) -> &[Panel] {
        &self.panels
    }

    pub fn share(&self) -> Share {
        self.share
    }
}

fn panel(first: &PanelReading, second: &PanelReading) -> Option<Panel> {
    let common: Vec<(&SeriesReading, &SeriesReading)> = first
        .series
        .iter()
        .filter_map(|(own, one)| Some((one, second.series.get(own)?)))
        .filter(|(one, other)| one.places().any(|at| other.read_at(at).is_some()))
        .collect();
    if common.is_empty() {
        return None;
    }
    let places = places(first, second, &common);
    let series: Vec<Series> = common
        .iter()
        .map(|(one, other)| series(one, other, &places))
        .collect();
    let clear = CLEAR * width(&series);
    let steps = steps(first, second, &places, &series);
    Some(Panel {
        title: first.title.clone().min(second.title.clone()),
        places,
        series,
        steps,
        clear,
        gathered: first.own.is_none() || second.own.is_none(),
    })
}

/// The places at which some series has a point in both readings, in an order
/// that does not depend on which reading comes first.
fn places(
    first: &PanelReading,
    second: &PanelReading,
    common: &[(&SeriesReading, &SeriesReading)],
) -> Vec<String> {
    let held: BTreeSet<&String> = common
        .iter()
        .flat_map(|(one, other)| one.places().filter(|at| other.read_at(at).is_some()))
        .collect();
    let mut places: Vec<String> = held.into_iter().cloned().collect();
    places.sort_by_cached_key(|at| (rank(first, at) + rank(second, at), at.clone()));
    places
}

fn rank(panel: &PanelReading, place: &str) -> usize {
    let at = panel.places.iter().position(|one| one == place);
    at.unwrap_or(panel.places.len())
}

fn series(one: &SeriesReading, other: &SeriesReading, places: &[String]) -> Series {
    let value = |place: &String| {
        let (a, b) = (one.read_at(place)?, other.read_at(place)?);
        Some(Value {
            low: a.min(b),
            high: a.max(b),
        })
    };
    Series {
        name: one.name.clone().min(other.name.clone()),
        values: places.iter().map(value).collect(),
    }
}

/// From the lowest to the highest value of a panel.
fn width(series: &[Series]) -> f64 {
    let values = series.iter().flat_map(|one| one.values.iter().flatten());
    let (low, high) = values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value.middle()), high.max(value.middle()))
    });
    (high - low).max(0.0)
}

fn steps(
    first: &PanelReading,
    second: &PanelReading,
    places: &[String],
    series: &[Series],
) -> Vec<(usize, usize)> {
    let whole: Vec<usize> = (0..places.len())
        .filter(|&at| series.iter().all(|one| one.values[at].is_some()))
        .collect();
    let forward = |panel: &PanelReading, a: usize, b: usize| {
        rank(panel, &places[a]) < rank(panel, &places[b])
    };
    let pairs = whole.windows(2).map(|pair| (pair[0], pair[1]));
    pairs
        .filter(|&(a, b)| forward(first, a, b) && forward(second, a, b))
        .collect()
}

/// A point by the place of its panel in the list, its series and its place.
fn points(reading: &GraphReading) -> BTreeSet<(usize, &str, &str)> {
    let mut points = BTreeSet::new();
    for (panel, at) in reading.panels.iter().zip(0..) {
        for (own, series) in &panel.series {
            points.extend(
                series
                    .places()
                    .map(|place| (at, own.as_str(), place.as_str())),
            );
        }
    }
    points
}

fn share(first: &GraphReading, second: &GraphReading, panels: &[Panel]) -> Share {
    let of = points(first).union(&points(second)).count();
    let near = panels.iter().map(|panel| {
        let values = panel
            .series
            .iter()
            .flat_map(|one| one.values.iter().flatten());
        values.filter(|value| value.spread() <= panel.clear).count()
    });
    Share {
        agreed: near.sum(),
        of,
    }
}
