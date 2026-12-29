use contract::{Memory, Timestamp};

use crate::error::ScheduleError;
use crate::history::{DAY_MILLIS, History, days_between};
use crate::model::Model;
use crate::recall::Recall;
use crate::review::Review;

const CHANCE_WHEN_DUE: f32 = 0.9;
const MINUTE_MILLIS: i128 = 60_000;
const SHORTEST_WAIT_DAYS: f64 = 10.0 / 1_440.0;
const LONGEST_WAIT_DAYS: f64 = 365.0;

/// Plans reviews with the default FSRS 7 settings.
#[derive(Default)]
pub struct Schedule {
    model: Model,
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads all reviews of one question, oldest first. The `Memory` returned
    /// is for showing and saving only: the model also carries a fast stability
    /// that `Memory` cannot hold, so always pass the whole history here again.
    pub fn recall(&self, reviews: &[Review]) -> Result<Option<Recall>, ScheduleError> {
        let Some(history) = History::read(reviews)? else {
            return Ok(None);
        };
        let state = self.model.state(&history.steps)?;
        let wait = self.model.days_until(state, CHANCE_WHEN_DUE);
        let due = due_after(history.last, wait)?;
        let memory = Memory::new(state.stability(), state.difficulty(), due)
            .map_err(|_| ScheduleError::Model)?;
        Ok(Some(Recall {
            memory,
            lapses: history.lapses(),
            state,
            last: history.last,
        }))
    }

    /// The chance, from 0 to 1, to recall the answer at a moment. Before the
    /// last counted review it is the chance at that review.
    pub fn chance(&self, recall: &Recall, at: Timestamp) -> f64 {
        let days = days_between(recall.last, at).max(0.0);
        self.model.chance_after(recall.state, days)
    }
}

/// The wait stays between both limits, also after rounding to a whole minute.
fn due_after(last: Timestamp, wait_days: f64) -> Result<Timestamp, ScheduleError> {
    if !wait_days.is_finite() {
        return Err(ScheduleError::Model);
    }
    let last = i128::from(last.as_millis());
    let due = last + millis(wait_days.clamp(SHORTEST_WAIT_DAYS, LONGEST_WAIT_DAYS));
    let latest = last + millis(LONGEST_WAIT_DAYS);
    let minute = (due + MINUTE_MILLIS - 1)
        .min(latest)
        .div_euclid(MINUTE_MILLIS);
    i64::try_from(minute * MINUTE_MILLIS)
        .map(Timestamp::from_millis)
        .map_err(|_| ScheduleError::DueOutOfRange)
}

fn millis(days: f64) -> i128 {
    (days * DAY_MILLIS).round() as i128
}
