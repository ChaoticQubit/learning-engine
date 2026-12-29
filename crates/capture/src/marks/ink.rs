use contract::Picture;

use super::between::Between;
use super::numbers::paper as number;
use super::quantile::{middle, quantile};

/// A picture with the paper behind its print, and how dark each pixel is
/// against that paper.
pub(crate) struct Ink {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) colour: Vec<[f32; 3]>,
    pub(crate) paper: Vec<[f32; 3]>,
    pub(crate) dark: Vec<f32>,
    pub(crate) noise: f32,
}

impl Ink {
    pub(crate) fn new(picture: &Picture, letter: f32) -> Self {
        let (width, height) = (picture.width() as usize, picture.height() as usize);
        let colour: Vec<[f32; 3]> = picture
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2]].map(|c| (f32::from(c) + 1.0) / 256.0))
            .collect();
        let block = ((letter * number::BLOCK_IN_LETTERS) as usize).max(number::SMALLEST_BLOCK);
        let cells = Cells::of(&colour, [width, height], block).smoothed();
        let paper = cells.spread([width, height], block);
        let dark: Vec<f32> = colour
            .iter()
            .zip(&paper)
            .map(|(pixel, paper)| 1.0 - light(*pixel) / light(*paper))
            .collect();
        let noise = noise(&dark, width, height);
        Self {
            width,
            height,
            colour,
            paper,
            dark,
            noise,
        }
    }

    /// The number of the pixel at a place, the nearest one inside the picture.
    pub(crate) fn pixel(&self, x: f32, y: f32) -> usize {
        let column = x.clamp(0.0, self.width as f32 - 1.0) as usize;
        let row = y.clamp(0.0, self.height as f32 - 1.0) as usize;
        row * self.width + column
    }

    /// The darkness between four pixels, 0 outside the picture.
    pub(crate) fn at(&self, x: f32, y: f32) -> f32 {
        if x < 0.0 || y < 0.0 || x >= self.width as f32 - 1.0 || y >= self.height as f32 - 1.0 {
            return 0.0;
        }
        let (x0, y0) = (x as usize, y as usize);
        let (ax, ay) = (x - x0 as f32, y - y0 as f32);
        let i = y0 * self.width + x0;
        let top = self.dark[i] * (1.0 - ax) + self.dark[i + 1] * ax;
        let below = i + self.width;
        let bottom = self.dark[below] * (1.0 - ax) + self.dark[below + 1] * ax;
        top * (1.0 - ay) + bottom * ay
    }
}

fn light(pixel: [f32; 3]) -> f32 {
    let parts = pixel.iter().zip(number::LIGHT);
    parts.map(|(value, weight)| value * weight).sum()
}

fn noise(dark: &[f32], width: usize, height: usize) -> f32 {
    let mut rough = Vec::new();
    for y in (2..height - 2).step_by(5) {
        let row = (2..width - 2).step_by(5).map(|x| y * width + x);
        rough.extend(
            row.filter(|&i| dark[i].abs() < number::BARE)
                .map(|i| (dark[i] - 0.5 * (dark[i - 2] + dark[i + 2])).abs()),
        );
    }
    middle(rough) * number::NOISE_GAIN
}

struct Cells {
    across: usize,
    down: usize,
    values: Vec<[f32; 3]>,
}

impl Cells {
    fn of(colour: &[[f32; 3]], [width, height]: [usize; 2], block: usize) -> Self {
        let (across, down) = (width.div_ceil(block), height.div_ceil(block));
        let values = (0..across * down)
            .map(|cell| {
                let (left, top) = (cell % across * block, cell / across * block);
                let rows = (top..(top + block).min(height)).step_by(2);
                let pixels: Vec<usize> = rows
                    .flat_map(|y| {
                        let columns = (left..(left + block).min(width)).step_by(2);
                        columns.map(move |x| y * width + x)
                    })
                    .collect();
                per_channel(&pixels, colour, number::BRIGHT_SHARE_OF_BLOCK)
            })
            .collect();
        Self {
            across,
            down,
            values,
        }
    }

    fn smoothed(&self) -> Self {
        let values = (0..self.values.len())
            .map(|cell| {
                let (bx, by) = (cell % self.across, cell / self.across);
                let rows = by.saturating_sub(1)..(by + 2).min(self.down);
                let near: Vec<usize> = rows
                    .flat_map(|y| {
                        let columns = bx.saturating_sub(1)..(bx + 2).min(self.across);
                        columns.map(move |x| y * self.across + x)
                    })
                    .collect();
                per_channel(&near, &self.values, number::SMOOTHING_SHARE)
            })
            .collect();
        Self { values, ..*self }
    }

    fn spread(&self, [width, height]: [usize; 2], block: usize) -> Vec<[f32; 3]> {
        let place = |pixel: usize, cells: usize| {
            Between::of((pixel as f32 + 0.5) / block as f32 - 0.5, cells)
        };
        let cell = |column: usize, row: usize| self.values[row * self.across + column];
        (0..width * height)
            .map(|i| {
                let (x, y) = (place(i % width, self.across), place(i / width, self.down));
                let [top, bottom] = [y.first, y.second].map(|row| {
                    let (left, right) = (cell(x.first, row), cell(x.second, row));
                    std::array::from_fn::<f32, 3, _>(|k| x.mix(left[k], right[k]))
                });
                std::array::from_fn(|k| y.mix(top[k], bottom[k]))
            })
            .collect()
    }
}

fn per_channel(places: &[usize], values: &[[f32; 3]], share: f32) -> [f32; 3] {
    std::array::from_fn(|channel| {
        let mut picked: Vec<f32> = places.iter().map(|&i| values[i][channel]).collect();
        quantile(&mut picked, share)
    })
}
