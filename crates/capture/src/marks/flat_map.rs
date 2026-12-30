use contract::Picture;

use super::between::Between;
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
    height: usize,
    rows: Vec<f32>,
}

impl FlatMap {
    pub(crate) const fn level() -> Self {
        Self {
            width: 0,
            height: 0,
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
        Self {
            width,
            height: ink.height,
            rows,
        }
    }

    /// Where a place of the flattened picture lies in the picture before. A
    /// place that the bend moved over an edge is taken from that edge.
    pub fn to_source(&self, [x, y]: Point) -> Point {
        if self.width == 0 {
            return [x, y];
        }
        let column = (x.round().max(0.0) as usize).min(self.width - 1);
        let count = self.rows.len() / self.width;
        let rows = Between::of(y / number::ROW_STEP as f32, count);
        let at = |row: usize| self.rows[row * self.width + column];
        let from = rows.mix(at(rows.first), at(rows.second));
        [x, from.clamp(0.0, (self.height - 1) as f32)]
    }

    pub(crate) fn render(&self, source: &Picture) -> Result<Picture, CaptureError> {
        let (width, height) = (source.width() as usize, source.height() as usize);
        let pixels = source.pixels();
        let mut out = Vec::with_capacity(pixels.len());
        for y in 0..height {
            for x in 0..width {
                let from = self.to_source([x as f32, y as f32])[1];
                let rows = Between::of(from, height);
                let [a, b] = [rows.first, rows.second].map(|row| (row * width + x) * 4);
                let mixed = |c: usize| rows.mix(pixels[a + c].into(), pixels[b + c].into());
                out.extend((0..3).map(|c| mixed(c).round().clamp(0.0, 255.0) as u8));
                out.push(255);
            }
        }
        Picture::new(source.width(), source.height(), out).map_err(|_| CaptureError::PictureSize {
            width: source.width(),
            height: source.height(),
        })
    }
}
