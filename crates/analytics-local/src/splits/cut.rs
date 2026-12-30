use contract::Period;
use gateway_analytics::Fact;

use super::Key;
use crate::words::active;

/// The lower end in seconds of each step of the time for a question.
const STEPS: [i64; 5] = [0, 15, 30, 45, 60];

/// Whether a step starts at this many seconds.
pub(super) fn is_step(from: i64) -> bool {
    STEPS.contains(&from)
}

/// The step of the time for a question, for a question with a time.
pub(super) fn length(fact: &Fact, _: Period) -> Option<Key<'_>> {
    let millis = active(fact)?;
    let step = STEPS.iter().rev().find(|&&from| millis >= from * 1000);
    step.map(|&from| Key::Number(from))
}
