use contract::Grade;

use crate::scenery::light::Light;
use crate::scenery::trail::{HOUSE, STRETCH, Spot, round_spot};

/// How many finished stops stay in sight behind the walker.
const BEHIND: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub plate: String,
    pub light: Light,
    pub here: bool,
}

/// The stretch of a round that is in sight.
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub stops: Vec<Stop>,
    pub walker: Spot,
}

/// The way at question `at` of `total`, counted from 0, with `lights` for the
/// questions answered so far.
pub fn strip(lights: &[Light], at: usize, total: usize) -> Strip {
    let shown = total.min(STRETCH);
    let skip = at.saturating_sub(BEHIND).min(total - shown);
    let stops = (skip..skip + shown)
        .map(|number| Stop {
            plate: (number + 1).to_string(),
            light: lights.get(number).copied().unwrap_or(Light::Low),
            here: number == at,
        })
        .collect();
    let walker = if at < total {
        round_spot(at - skip, shown)
    } else {
        HOUSE
    };
    Strip { stops, walker }
}

/// How a lamp burns after its question: only a whole answer lights it, and a
/// question that does not count stays low.
pub fn light_of(grade: Option<Grade>, partly: bool) -> Light {
    match grade {
        Some(Grade::Good) if !partly => Light::Lit,
        Some(_) => Light::Out,
        None => Light::Low,
    }
}
