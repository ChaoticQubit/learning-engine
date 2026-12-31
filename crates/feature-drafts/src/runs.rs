use contract::CharRange;

/// More characters than this between two ranges and they are asked about apart.
const FAR_APART: u32 = 200;

/// The ranges of one mark in the groups that are asked about together. They
/// come in page order, as the ranges of a mark do.
pub fn runs(ranges: &[CharRange]) -> Vec<Vec<CharRange>> {
    let near = |before: &CharRange, after: &CharRange| {
        after.start().saturating_sub(before.end()) <= FAR_APART
    };
    ranges.chunk_by(near).map(<[_]>::to_vec).collect()
}
