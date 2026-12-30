use gateway_pdf::Frame;

use crate::Refusal;
use crate::place::{Place, apart};

/// The covers of what two readings of one figure, drawn at different widths,
/// both place. A recogniser misses at one width a second copy that it reads at
/// another, so only the labels of this answer are safe to cover. Both must be
/// the answers for the same labels.
pub fn agreed(
    one: &[Result<Place, Refusal>],
    other: &[Result<Place, Refusal>],
) -> Vec<Result<Frame, Refusal>> {
    assert_eq!(one.len(), other.len(), "answers for the same labels");
    let both = |(one, other): (&Result<Place, Refusal>, &Result<Place, Refusal>)| {
        let (one, other) = (one.as_ref(), other.as_ref());
        let (one, other) = (one.map_err(|why| *why)?, other.map_err(|why| *why)?);
        one.with(other).ok_or(Refusal::MoreThanOnce)
    };
    apart(one.iter().zip(other).map(both).collect())
        .into_iter()
        .map(|place| place.map(|place| place.cover()))
        .collect()
}
