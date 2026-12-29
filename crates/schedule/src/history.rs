use contract::{Grade, Timestamp};

use crate::error::ScheduleError;
use crate::review::Review;

pub(crate) const DAY_MILLIS: f64 = 86_400_000.0;

/// One counted answer and the days since the counted answer before it.
#[derive(Clone, Copy)]
pub(crate) struct Step {
    pub(crate) passed: bool,
    pub(crate) days: f64,
}

/// The reviews that count: every one but `Unsure`.
pub(crate) struct History {
    pub(crate) steps: Vec<Step>,
    pub(crate) last: Timestamp,
}

impl History {
    pub(crate) fn read(reviews: &[Review]) -> Result<Option<Self>, ScheduleError> {
        check_order(reviews)?;
        let mut steps = Vec::new();
        let mut last = None;
        for (passed, at) in reviews.iter().filter_map(counted) {
            let days = last.map_or(0.0, |before| days_between(before, at));
            steps.push(Step { passed, days });
            last = Some(at);
        }
        Ok(last.map(|last| Self { steps, last }))
    }

    pub(crate) fn lapses(&self) -> u32 {
        let lapsed = |pair: &&[Step]| pair[0].passed && !pair[1].passed;
        let count = self.steps.windows(2).filter(lapsed).count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }
}

/// Days from one moment to another, below 0 when `to` is the earlier one.
pub(crate) fn days_between(from: Timestamp, to: Timestamp) -> f64 {
    let millis = i128::from(to.as_millis()) - i128::from(from.as_millis());
    millis as f64 / DAY_MILLIS
}

fn check_order(reviews: &[Review]) -> Result<(), ScheduleError> {
    let back = reviews.windows(2).position(|pair| pair[1].at < pair[0].at);
    match back {
        Some(before) => Err(ScheduleError::BackInTime {
            position: before + 1,
        }),
        None => Ok(()),
    }
}

fn counted(review: &Review) -> Option<(bool, Timestamp)> {
    match review.grade {
        Grade::Again => Some((false, review.at)),
        Grade::Good => Some((true, review.at)),
        Grade::Unsure => None,
    }
}
