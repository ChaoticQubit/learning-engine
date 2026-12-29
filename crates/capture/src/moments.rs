use std::time::Duration;

use crate::Moment;

/// How many moments a stretch keeps.
const KEPT: usize = 3;

/// Keeps the sharpest moments that lie apart from each other, best first.
pub(crate) fn keep(best: &mut Vec<Moment>, new: Moment, apart: Duration) {
    let near = |other: &Moment| other.at.abs_diff(new.at) < apart;
    if best
        .iter()
        .any(|other| near(other) && other.sharpness >= new.sharpness)
    {
        return;
    }
    best.retain(|other| !near(other));
    let place = best.partition_point(|other| other.sharpness >= new.sharpness);
    best.insert(place, new);
    best.truncate(KEPT);
    debug_assert!(best.is_sorted_by(|one, two| one.sharpness >= two.sharpness));
}
