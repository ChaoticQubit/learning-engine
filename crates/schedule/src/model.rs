use fsrs::{FSRS, FSRSItem, FSRSReview, MemoryState};

use crate::error::ScheduleError;
use crate::history::Step;

/// The memory model, the only part that knows the outside library.
#[derive(Default)]
pub(crate) struct Model(FSRS);

/// The three numbers the model carries from one review to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct State(MemoryState);

impl Model {
    pub(crate) fn state(&self, steps: &[Step]) -> Result<State, ScheduleError> {
        let reviews = steps.iter().map(review).collect();
        let state = self.0.memory_state(FSRSItem { reviews }, None);
        state.map(State).map_err(|_| ScheduleError::Model)
    }

    pub(crate) fn days_until(&self, state: State, chance: f32) -> f64 {
        f64::from(self.0.next_interval_for_state(state.0, chance))
    }

    pub(crate) fn chance_after(&self, state: State, days: f64) -> f64 {
        f64::from(self.0.current_retrievability(state.0, days as f32))
    }
}

impl State {
    pub(crate) fn stability(self) -> f64 {
        f64::from(self.0.stability)
    }

    pub(crate) fn difficulty(self) -> f64 {
        f64::from(self.0.difficulty)
    }
}

fn review(step: &Step) -> FSRSReview {
    FSRSReview {
        rating: if step.passed { 3 } else { 1 },
        delta_t: step.days as f32,
    }
}
