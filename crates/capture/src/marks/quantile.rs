/// The value that `share` of the values lie below, 0 where there is none.
pub(crate) fn quantile(values: &mut [f32], share: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let place = ((values.len() - 1) as f32 * share) as usize;
    *values.select_nth_unstable_by(place, f32::total_cmp).1
}

/// The lower of the two middle values.
pub(crate) fn middle(mut values: Vec<f32>) -> f32 {
    quantile(&mut values, 0.5)
}
