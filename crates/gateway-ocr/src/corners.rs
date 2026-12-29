use crate::ReadingError;

/// How far past an edge a corner may be, as a share of that side. A reader
/// gives such a corner for text that touches the edge.
const OVERSHOOT: f32 = 0.02;

/// The four corners of a piece of text in pixels of the picture, from its own
/// top left, clockwise. Each lies in the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corners([[f32; 2]; 4]);

impl Corners {
    /// Brings a corner a little past an edge to the edge, and refuses one that
    /// is further out or not a number.
    pub fn fitted(points: [[f32; 2]; 4], width: u32, height: u32) -> Result<Self, ReadingError> {
        let sides = [width as f32, height as f32];
        let near = |point: &[f32; 2]| {
            point.iter().zip(sides).all(|(value, side)| {
                let slack = side * OVERSHOOT;
                (-slack..=side + slack).contains(value)
            })
        };
        if !points.iter().all(near) {
            return Err(ReadingError::OutsidePicture);
        }
        Ok(Self(points.map(|[x, y]| {
            [x.clamp(0.0, sides[0]), y.clamp(0.0, sides[1])]
        })))
    }

    pub const fn points(self) -> [[f32; 2]; 4] {
        self.0
    }
}
