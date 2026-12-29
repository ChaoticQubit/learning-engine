use super::numbers::flat as number;
use super::slope::{Slope, Window};

/// The slope of the text at every place of a picture, on a grid.
pub(crate) struct SlopeField {
    step: [f32; 2],
    across: usize,
    down: usize,
    values: Vec<f32>,
}

impl SlopeField {
    pub(crate) fn new(window: &Window<'_>, slopes: &[Slope]) -> Self {
        let step = number::GRID.map(|g| g * window.boxes);
        let across = (window.ink.width as f32 / step[0]) as usize + 2;
        let down = (window.ink.height as f32 / step[1]) as usize + 2;
        let values = (0..across * down)
            .map(|i| {
                let at = [(i % across) as f32 * step[0], (i / across) as f32 * step[1]];
                around(window, slopes, at)
            })
            .collect();
        Self {
            step,
            across,
            down,
            values,
        }
    }

    pub(crate) fn at(&self, x: f32, y: f32) -> f32 {
        let fx = (x / self.step[0]).clamp(0.0, self.across as f32 - 1.001);
        let fy = (y / self.step[1]).clamp(0.0, self.down as f32 - 1.001);
        let (i, j) = (fx as usize, fy as usize);
        let (a, b) = (fx - i as f32, fy - j as f32);
        let row = |j: usize| {
            let first = j * self.across + i;
            self.values[first] * (1.0 - a) + self.values[first + 1] * a
        };
        row(j) * (1.0 - b) + row(j + 1) * b
    }
}

fn around(window: &Window<'_>, slopes: &[Slope], at: [f32; 2]) -> f32 {
    let reach = [
        number::REACH[0] * window.boxes * window.shrink,
        number::REACH[1] * window.boxes,
    ];
    let mut wider = 1.0;
    loop {
        let mut near: Vec<(f32, f32)> = slopes
            .iter()
            .filter_map(|s| {
                let x = (s.at[0] - at[0]) / (reach[0] * wider);
                let y = (s.at[1] - at[1]) / (reach[1] * wider);
                let far = x * x + y * y;
                (far < 6.0).then(|| (s.slope, s.weight * (-0.5 * far).exp()))
            })
            .collect();
        let total: f32 = near.iter().map(|x| x.1).sum();
        if total > number::ENOUGH_WEIGHT || wider > number::WIDEST_REACH {
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            return middle_mean(&near, total);
        }
        wider *= number::REACH_GROWTH;
    }
}

fn middle_mean(sorted: &[(f32, f32)], total: f32) -> f32 {
    let (mut before, mut sum, mut weights) = (0.0, 0.0, 0.0);
    for &(slope, weight) in sorted {
        let place = (before + 0.5 * weight) / total.max(1e-6);
        if place > number::MIDDLE[0] && place < number::MIDDLE[1] {
            sum += slope * weight;
            weights += weight;
        }
        before += weight;
    }
    if weights > 0.0 { sum / weights } else { 0.0 }
}
