use gateway_pdf::Frame;

use crate::Refusal;
use crate::area::Area;

/// What two readings of one figure, drawn at different widths, both place. A
/// recogniser misses at one width a second copy that it reads at another, so
/// only the labels of this answer are safe to cover. Both must be the answers
/// for the same labels.
pub fn agreed(
    one: &[Result<Frame, Refusal>],
    other: &[Result<Frame, Refusal>],
) -> Vec<Result<Frame, Refusal>> {
    assert_eq!(one.len(), other.len(), "answers for the same labels");
    one.iter()
        .zip(other)
        .map(|(&one, &other)| both(one?, other?))
        .collect()
}

fn both(one: Frame, other: Frame) -> Result<Frame, Refusal> {
    let [one, other] = [one, other].map(|frame| {
        Area::around([
            [frame.left(), frame.top()],
            [frame.right(), frame.top()],
            [frame.right(), frame.bottom()],
            [frame.left(), frame.bottom()],
        ])
    });
    let around = one.with(other);
    Frame::new(around.left, around.top, around.right, around.bottom)
        .filter(|_| one.overlaps(other))
        .ok_or(Refusal::MoreThanOnce)
}
