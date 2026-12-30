//! Frames painted over a picture, pixel by pixel, so that nothing of what is
//! under them is left.

use gateway_pdf::Cover;
use hayro::kurbo::{Affine, Rect};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255; 4];
const GREY: [u8; 4] = [150, 150, 150, 255];

/// The border of the asked cover is this part of the width of the picture, and
/// no thinner than [`THINNEST`].
const BORDER_OF_WIDTH: u16 = 200;
const THINNEST: f64 = 4.0;

/// Paints each cover grey, and the asked ones last, white within a black
/// border. A cover reaches one pixel past every pixel its frame touches, where
/// the smoothed edge of a letter may lie.
pub(crate) fn paint_over(pixels: &mut [u8], sides: (u16, u16), place: Affine, covers: &[Cover]) {
    let reached = |cover: &Cover| {
        let frame = cover.frame;
        let (left, top) = (f64::from(frame.left()), f64::from(frame.top()));
        let (right, bottom) = (f64::from(frame.right()), f64::from(frame.bottom()));
        place
            .transform_rect_bbox(Rect::new(left, top, right, bottom))
            .expand()
            .inflate(1.0, 1.0)
    };
    for cover in covers.iter().filter(|cover| !cover.asked) {
        fill(pixels, sides, reached(cover), GREY);
    }
    let border = f64::from(sides.0 / BORDER_OF_WIDTH).max(THINNEST);
    for cover in covers.iter().filter(|cover| cover.asked) {
        let outer = reached(cover);
        fill(pixels, sides, outer, BLACK);
        let inner = outer.inflate(-border, -border);
        if inner.width() > 0.0 && inner.height() > 0.0 {
            fill(pixels, sides, inner, WHITE);
        }
    }
}

/// Fills what of the box of whole pixels lies in the picture.
fn fill(pixels: &mut [u8], (across, down): (u16, u16), area: Rect, colour: [u8; 4]) {
    let seen = |at: f64, most: u16| at.clamp(0.0, f64::from(most)) as usize;
    let (left, right) = (seen(area.x0, across), seen(area.x1, across));
    let (top, bottom) = (seen(area.y0, down), seen(area.y1, down));
    let rows = pixels.chunks_exact_mut(usize::from(across) * 4);
    for row in rows.take(bottom).skip(top) {
        let (part, _) = row[left * 4..right * 4].as_chunks_mut::<4>();
        part.fill(colour);
    }
}
