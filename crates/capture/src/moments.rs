use std::time::Duration;

use crate::Moment;

/// How many moments a stretch keeps.
const KEPT: usize = 3;

/// The sharpest moments that lie apart from each other, best first. Of two that
/// are equally sharp the earlier one counts as better.
pub(crate) fn sharpest(mut all: Vec<Moment>, apart: Duration) -> Vec<Moment> {
    all.sort_by(|one, two| {
        two.sharpness
            .total_cmp(&one.sharpness)
            .then(one.at.cmp(&two.at))
    });
    let mut best: Vec<Moment> = Vec::with_capacity(KEPT);
    for moment in all {
        if best.len() == KEPT {
            break;
        }
        if best.iter().all(|kept| kept.at.abs_diff(moment.at) >= apart) {
            best.push(moment);
        }
    }
    debug_assert!(best.is_sorted_by(|one, two| one.sharpness >= two.sharpness));
    best
}
