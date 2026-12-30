use contract::Mark;

/// From how sure on a mark is not asked about. It rests on one video with
/// underlines only: true underlines gave 0.88 to 1.0, the one false mark 0.21,
/// and marks seen in too few frames are given at most 0.2.
pub const SURE_FROM: f32 = 0.5;

pub fn is_sure(mark: &Mark) -> bool {
    mark.found.sure.get() >= SURE_FROM
}
