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

/// The middle value, the mean of the two middle ones where the count is even,
/// and nothing where there is no value.
pub(crate) fn median(mut values: Vec<f32>) -> Option<f32> {
    values.sort_by(f32::total_cmp);
    let half = values.len() / 2;
    let upper = *values.get(half)?;
    let lower = if values.len() % 2 == 0 {
        values[half - 1]
    } else {
        upper
    };
    Some((lower + upper) * 0.5)
}
