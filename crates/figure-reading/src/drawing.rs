mod agreed;
mod asked;
mod check;
mod claim;
mod pick;
mod reach;
mod words;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::reply::{Refusal, key, list, parsed, word};

pub use agreed::{Drawing, End, Inside, Line, Part, Possible, Way};
pub use asked::{LineKind, LineProof, LineQuestion};

pub(crate) const MOST_PARTS: usize = 40;
pub(crate) const MOST_LINES: usize = 60;

/// Two names by their keys: of a line the smaller one first.
type Pair = (String, String);

/// Where the arrow heads of a line point, seen from the pair it joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Head {
    ToSecond,
    ToFirst,
    Both,
    /// A line without any.
    Plain,
}

struct Listed {
    name: String,
    twice: bool,
}

/// One reading of a drawing. Parts with one name are one part.
pub struct DrawingReading {
    parts: BTreeMap<String, Listed>,
    lines: BTreeMap<Pair, BTreeSet<Head>>,
    inside: BTreeSet<Pair>,
    dropped: usize,
    /// Whether a line was seen that no two listed parts could be found for.
    loose: bool,
}

impl DrawingReading {
    /// An entry that is not whole is dropped, as is a line to a part that the
    /// reply does not list. A part may be given by its name alone.
    pub fn read(reply: &str) -> Result<Self, Refusal> {
        let reply = parsed(reply)?;
        let parts = list(&reply, "parts", MOST_PARTS)?;
        let arrows = list(&reply, "arrows", MOST_LINES)?;
        let mut reading = Self {
            parts: BTreeMap::new(),
            lines: BTreeMap::new(),
            inside: BTreeSet::new(),
            dropped: 0,
            loose: false,
        };
        for part in parts {
            let taken = reading.take_part(part);
            reading.dropped += usize::from(taken.is_none());
        }
        for arrow in arrows {
            let taken = reading.take_line(arrow);
            reading.dropped += usize::from(taken != Some(true));
            reading.loose |= taken.is_none();
        }
        Ok(reading)
    }

    /// The entries of the reply that were not taken.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    fn take_part(&mut self, part: &Value) -> Option<()> {
        let name = word(part.get("name").or(Some(part)))?;
        let own = key(&name);
        if own.is_empty() {
            return None;
        }
        let outer = word(part.get("inside")).map(|outer| key(&outer));
        if let Some(outer) = outer.filter(|outer| !outer.is_empty() && *outer != own) {
            self.inside.insert((own.clone(), outer));
        }
        self.list_part(own, name);
        Some(())
    }

    fn list_part(&mut self, own: String, name: String) {
        match self.parts.get_mut(&own) {
            Some(listed) => {
                listed.twice = true;
                if name < listed.name {
                    listed.name = name;
                }
            }
            None => {
                self.parts.insert(own, Listed { name, twice: false });
            }
        }
    }

    /// Whether the line was taken, which one from a part to itself is not.
    /// `None` for one that could stand anywhere.
    fn take_line(&mut self, arrow: &Value) -> Option<bool> {
        let from = self.listed(arrow.get("from"))?;
        let to = self.listed(arrow.get("to"))?;
        if from == to {
            return Some(false);
        }
        let forward = from < to;
        let pair = if forward { (from, to) } else { (to, from) };
        let head = match arrow.get("heads")?.as_str()? {
            "to" if forward => Head::ToSecond,
            "to" => Head::ToFirst,
            "both" => Head::Both,
            "none" => Head::Plain,
            _ => return None,
        };
        self.lines.entry(pair).or_default().insert(head);
        Some(true)
    }

    fn listed(&self, value: Option<&Value>) -> Option<String> {
        let own = key(&word(value)?);
        self.parts.contains_key(&own).then_some(own)
    }
}
