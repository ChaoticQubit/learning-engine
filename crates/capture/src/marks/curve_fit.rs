use super::ink::Ink;
use super::numbers::{baseline as number, paper};
use super::quantile::middle;
use super::reading::Point;

/// The curve under a line: shift, rise and bend, and the letter height.
#[derive(Clone, Copy)]
pub(crate) struct Fit {
    pub(crate) curve: [f32; 3],
    pub(crate) letter: f32,
}

/// The curve and letter height that the columns of a line agree with best.
pub(crate) fn fit(profile: &Profile, length: f32, around: Option<f32>) -> Fit {
    let boxes = profile.boxes;
    let step = ((boxes * number::FIT_STEP / number::SAMPLE_STEP) as usize).max(1);
    let letters: Vec<f32> = match around {
        Some(letter) => number::AROUND.map(|k| k * letter).to_vec(),
        None => number::LETTER_HEIGHTS.map(|k| k * boxes).to_vec(),
    };
    let none = Fit {
        curve: [0.0; 3],
        letter: paper::LETTER_OF_BOX * boxes,
    };
    let mut best = (f32::MIN, none);
    let shapes = shapes(length / boxes);
    for letter in letters {
        for &[a, b, c] in &shapes {
            let curve = [a * boxes, (b + 4.0 * c) * boxes, -4.0 * c * boxes];
            let found = Fit { curve, letter };
            let score = score(profile, found, step, [a, b, c]);
            best = if score > best.0 { (score, found) } else { best };
        }
    }
    best.1
}

/// Every shift, rise and bend to try, in word box heights.
fn shapes(long: f32) -> Vec<[f32; 3]> {
    let rises = if long > number::MAY_RISE {
        number::RISE_STEPS
    } else {
        0
    };
    let bends = if long > number::MAY_BEND {
        number::BEND_STEPS
    } else {
        0
    };
    let tilts: Vec<[f32; 2]> = (-rises..=rises)
        .flat_map(|b| (-bends..=bends).map(move |c| [b, c].map(f32::from)))
        .collect();
    let [from, to] = number::SHIFT_STEPS;
    (from..=to)
        .flat_map(|a| {
            let shift = f32::from(a) * number::SHIFT_STEP;
            tilts
                .iter()
                .map(move |t| [shift, t[0] * number::RISE_STEP, t[1] * number::RISE_STEP])
        })
        .collect()
}

fn score(profile: &Profile, fit: Fit, step: usize, [a, b, c]: [f32; 3]) -> f32 {
    let [shift, rise, bend] = fit.curve;
    let columns = profile.columns();
    let (mut sum, mut count) = (0.0, 0.0);
    for i in (0..columns).step_by(step) {
        let z = i as f32 / columns as f32;
        sum += profile.response(i, shift + rise * z + bend * z * z, fit.letter);
        count += 1.0;
    }
    sum / count
        - number::SHIFT_COST * (a - number::USUAL_SHIFT).abs()
        - number::TILT_COST * (b.abs() + c.abs())
}

/// What the columns around evenly spaced places still ask of the curve.
pub(crate) fn knots(profile: &Profile, length: f32, fit: Fit) -> Vec<f32> {
    let boxes = profile.boxes;
    let count = ((length / (number::KNOT_EVERY * boxes)) as usize).max(1);
    let columns = profile.columns();
    let half = number::KNOT_HALF_WIDTH * boxes / number::SAMPLE_STEP;
    let raw: Vec<f32> = (0..=count)
        .map(|k| {
            let centre = k as f32 / count as f32 * columns as f32;
            let first = (centre - half).max(0.0) as usize;
            let past = ((centre + half) as usize).min(columns);
            knot(profile, first..past, fit)
        })
        .collect();
    (0..raw.len())
        .map(|i| middle(raw[i.saturating_sub(1)..(i + 2).min(raw.len())].to_vec()))
        .collect()
}

fn knot(profile: &Profile, near: std::ops::Range<usize>, fit: Fit) -> f32 {
    let [shift, rise, bend] = fit.curve;
    let columns = profile.columns() as f32;
    let score = |extra: f32| {
        let answers = near.clone().map(|i| {
            let z = i as f32 / columns;
            let v = shift + rise * z + bend * z * z + extra;
            profile.response(i, v, fit.letter)
        });
        let mean = answers.sum::<f32>() / near.len().max(1) as f32;
        mean - number::KNOT_COST * extra.abs() / profile.boxes
    };
    (-number::KNOT_STEPS..=number::KNOT_STEPS)
        .map(|e| f32::from(e) * number::KNOT_STEP * profile.boxes)
        .map(|extra| (extra, score(extra)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0.0, |best| best.0)
}

/// The darkness of a strip of the picture around the foot of a read line,
/// summed down each column so that bands of rows are read at once.
pub(crate) struct Profile {
    sums: Vec<Vec<f32>>,
    top: f32,
    rows: usize,
    /// The height of a word box of the line.
    pub(crate) boxes: f32,
}

impl Profile {
    pub(crate) fn new(ink: &Ink, [origin, along]: [Point; 2], length: f32, boxes: f32) -> Self {
        let columns = ((length / number::SAMPLE_STEP) as usize).max(2);
        let top = -number::ABOVE_BOX_FOOT * boxes;
        let rows = (number::BELOW_BOX_FOOT * boxes - top) as usize;
        let sums = (0..columns)
            .map(|i| {
                let u = i as f32 * number::SAMPLE_STEP;
                let mut sum = 0.0;
                let dark = (0..rows).map(|k| {
                    let v = top + k as f32;
                    let x = origin[0] + along[0] * u - along[1] * v;
                    let y = origin[1] + along[1] * u + along[0] * v;
                    sum += ink.at(x, y).clamp(0.0, number::DARKEST_COUNTED);
                    sum
                });
                std::iter::once(0.0).chain(dark).collect()
            })
            .collect();
        Self {
            sums,
            top,
            rows,
            boxes,
        }
    }

    pub(crate) fn columns(&self) -> usize {
        self.sums.len()
    }

    /// How much column `i` looks like letters that stand on `v` and are `xg`
    /// high.
    pub(crate) fn response(&self, i: usize, v: f32, xg: f32) -> f32 {
        let h = self.boxes;
        let foot = self.mean(i, v - number::FOOT_ROWS * h, v)
            - self.mean(i, v, v + number::UNDER_FOOT_ROWS * h);
        let [from, to] = number::OVER_TOP_ROWS;
        let top = self.mean(i, v - xg, v - xg + number::TOP_ROWS * h)
            - self.mean(i, v - xg - from * h, v - xg - to * h);
        foot + number::TOP_WEIGHT * top
    }

    fn mean(&self, i: usize, from: f32, to: f32) -> f32 {
        let row = |v: f32| ((v - self.top) as i32).clamp(0, self.rows as i32) as usize;
        let start = row(from);
        let end = row(to).max(start + 1).min(self.rows);
        if end <= start {
            return 0.0;
        }
        (self.sums[i][end] - self.sums[i][start]) / (end - start) as f32
    }
}
