use contract::{Grey, Picture};

const WIDTH: usize = 320;
const HEIGHT: usize = 120;

/// The strokes of the letters H, I, L and T: left, top, width, height.
const STROKES: [[usize; 4]; 7] = [
    [30, 30, 12, 60],
    [70, 30, 12, 60],
    [30, 54, 52, 12],
    [110, 30, 12, 60],
    [150, 30, 12, 60],
    [150, 78, 40, 12],
    [220, 30, 12, 60],
];

/// A small picture with letters on it. A blank one would not make Vision load
/// the part that reads them.
pub(super) fn warm_picture() -> Option<Picture<Grey>> {
    let mut pixels = vec![u8::MAX; WIDTH * HEIGHT];
    let bar = [[200, 30, 52, 12]];
    for [left, top, width, height] in STROKES.into_iter().chain(bar) {
        for row in pixels.chunks_mut(WIDTH).skip(top).take(height) {
            row[left..left + width].fill(0);
        }
    }
    Picture::new(WIDTH as u32, HEIGHT as u32, pixels).ok()
}
