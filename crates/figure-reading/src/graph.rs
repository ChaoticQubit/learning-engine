mod agreed;
mod judge;
mod maker;
mod offered;
mod question;
mod words;

use std::collections::BTreeMap;

use serde_json::Value;

use crate::reply::{Refusal, key, list, parsed, word};

pub use agreed::{Graph, Panel, Series, Value as Measured};
pub use question::{Deciding, GraphKind, GraphProof, GraphQuestion};

pub(crate) const MOST_SERIES: usize = 40;
pub(crate) const MOST_PLACES: usize = 20;

struct SeriesReading {
    name: String,
    /// None for a place that was given two values.
    points: BTreeMap<String, Option<f64>>,
}

impl SeriesReading {
    fn read_at(&self, place: &str) -> Option<f64> {
        self.points.get(place).copied().flatten()
    }

    fn places(&self) -> impl Iterator<Item = &String> {
        let read = self.points.iter().filter(|(_, value)| value.is_some());
        read.map(|(place, _)| place)
    }
}

struct PanelReading {
    /// None for the one panel of all series that have a single point.
    own: Option<String>,
    title: String,
    series: BTreeMap<String, SeriesReading>,
    /// In the order in which the reply first names them.
    places: Vec<String>,
}

/// One reading of a graph. Its panels are told apart by their titles and stand
/// in the order in which the reply first names them.
pub struct GraphReading {
    panels: Vec<PanelReading>,
    dropped: usize,
}

struct Entry {
    title: String,
    own: String,
    name: String,
    points: Vec<(String, f64)>,
}

impl GraphReading {
    /// A series without a name and a point without a place or a finite number
    /// are dropped.
    pub fn read(reply: &str) -> Result<Self, Refusal> {
        let reply = parsed(reply)?;
        let mut reading = Self {
            panels: Vec::new(),
            dropped: 0,
        };
        for series in list(&reply, "series", MOST_SERIES)? {
            reading.take(series)?;
        }
        Ok(reading)
    }

    /// The entries of the reply that were not taken.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    fn take(&mut self, series: &Value) -> Result<(), Refusal> {
        let name = word(series.get("name")).unwrap_or_default();
        let own = key(&name);
        let points = list(series, "points", MOST_PLACES);
        if points == Err(Refusal::TooMany) {
            return Err(Refusal::TooMany);
        }
        let (Ok(points), false) = (points, own.is_empty()) else {
            self.dropped += 1;
            return Ok(());
        };
        let taken: Vec<(String, f64)> = points.iter().filter_map(point).collect();
        self.dropped += points.len() - taken.len();
        if !taken.is_empty() {
            let title = word(series.get("panel")).unwrap_or_default();
            self.add(Entry {
                title,
                own,
                name,
                points: taken,
            });
        }
        Ok(())
    }

    fn add(&mut self, entry: Entry) {
        let single = entry.points.len() == 1;
        let title = if single { String::new() } else { entry.title };
        let panel = self.panel((!single).then(|| key(&title)), title);
        let series = panel.series.entry(entry.own);
        let series = series.or_insert_with(|| SeriesReading {
            name: entry.name.clone(),
            points: BTreeMap::new(),
        });
        if entry.name < series.name {
            series.name = entry.name;
        }
        for (place, value) in entry.points {
            if !panel.places.contains(&place) {
                panel.places.push(place.clone());
            }
            let held = series.points.entry(place).or_insert(Some(value));
            if *held != Some(value) {
                *held = None;
            }
        }
    }

    fn panel(&mut self, own: Option<String>, title: String) -> &mut PanelReading {
        let found = self.panels.iter().position(|panel| panel.own == own);
        let at = found.unwrap_or(self.panels.len());
        if found.is_none() {
            self.panels.push(PanelReading {
                own,
                title,
                series: BTreeMap::new(),
                places: Vec::new(),
            });
        }
        &mut self.panels[at]
    }
}

fn point(point: &Value) -> Option<(String, f64)> {
    let place = word(point.get("at")).filter(|place| !place.is_empty())?;
    let value = point.get("value")?;
    let number = value.as_f64();
    let number = number.or_else(|| value.as_str()?.trim().parse().ok())?;
    number.is_finite().then_some((place, number))
}
