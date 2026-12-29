use contract::Picture;

use super::ink::Ink;
use super::numbers::flat as number;
use super::reading::Point;
use super::slope_field::SlopeField;
use crate::CaptureError;

/// How the pixels of a flattened picture lie in the picture it was made from.
/// Only rows move, a pixel keeps its column.
#[derive(Clone, Debug)]
pub struct FlatMap {
    width: usize,
    rows: Vec<f32>,
}

impl FlatMap {
    pub(crate) const fn level() -> Self {
        Self {
            width: 0,
            rows: Vec::new(),
        }
    }

    pub(crate) fn new(field: &SlopeField, ink: &Ink, middle: f32) -> Self {
        let width = ink.width;
        let count = ink.height / number::ROW_STEP + 2;
        let middle = (middle.max(0.0) as usize).min(width - 1);
        let mut rows = Vec::with_capacity(count * width);
        for r in 0..count {
            let start = (r * number::ROW_STEP) as f32;
            let mut row = vec![start; width];
            let mut y = start;
            for (x, value) in row.iter_mut().enumerate().skip(middle + 1) {
                y += field.at(x as f32, y);
                *value = y;
            }
            let mut y = start;
            for (x, value) in row.iter_mut().enumerate().take(middle).rev() {
                y -= field.at(x as f32, y);
                *value = y;
            }
            rows.extend(row);
        }
        Self { width, rows }
    }

    /// Where a place of the flattened picture lies in the picture before.
    pub fn to_source(&self, [x, y]: Point) -> Point {
        if self.width == 0 {
            return [x, y];
        }
        let column = (x.round().max(0.0) as usize).min(self.width - 1);
        let count = self.rows.len() / self.width;
        let place = (y / number::ROW_STEP as f32).clamp(0.0, count as f32 - 1.001);
        let above = place as usize;
        let share = place - above as f32;
        let at = |row: usize| self.rows[row * self.width + column];
        [x, at(above) * (1.0 - share) + at(above + 1) * share]
    }

    pub(crate) fn render(&self, source: &Picture) -> Result<Picture, CaptureError> {
        let (width, height) = (source.width() as usize, source.height() as usize);
        let pixels = source.pixels();
        let mut out = Vec::with_capacity(pixels.len());
        for y in 0..height {
            for x in 0..width {
                let from = self.to_source([x as f32, y as f32])[1];
                let from = from.clamp(0.0, height as f32 - 1.001);
                let above = from as usize;
                let share = from - above as f32;
                let (a, b) = (above * width + x, (above + 1) * width + x);
                out.extend((0..3).map(|c| between(pixels[a * 4 + c], pixels[b * 4 + c], share)));
                out.push(255);
            }
        }
        Picture::new(source.width(), source.height(), out).map_err(|_| CaptureError::PictureSize {
            width: source.width(),
            height: source.height(),
        })
    }
}

fn between(above: u8, below: u8, share: f32) -> u8 {
    let mixed = f32::from(above) * (1.0 - share) + f32::from(below) * share;
    mixed.round().clamp(0.0, 255.0) as u8
}
