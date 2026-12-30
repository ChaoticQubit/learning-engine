/// A place between two neighbours in a row of values, never outside the row.
#[derive(Clone, Copy)]
pub(crate) struct Between {
    pub(crate) first: usize,
    pub(crate) second: usize,
    share: f32,
}

impl Between {
    pub(crate) fn of(place: f32, count: usize) -> Self {
        let last = count.saturating_sub(1);
        let place = place.max(0.0);
        let first = (place as usize).min(last);
        Self {
            first,
            second: (first + 1).min(last),
            share: (place - first as f32).min(1.0),
        }
    }

    pub(crate) fn mix(self, first: f32, second: f32) -> f32 {
        first * (1.0 - self.share) + second * self.share
    }
}
