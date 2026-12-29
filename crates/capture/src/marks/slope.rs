use super::ink::Ink;
use super::numbers::flat as number;
use super::quantile::middle;
use super::reading::ReadLine;

/// The slope of a line of text around one place, and how sharply it shows.
#[derive(Clone, Copy)]
pub(crate) struct Slope {
    pub(crate) at: [f32; 2],
    pub(crate) slope: f32,
    pub(crate) weight: f32,
}

/// The window of the picture that a slope is measured in.
pub(crate) struct Window<'a> {
    pub(crate) ink: &'a Ink,
    pub(crate) boxes: f32,
    pub(crate) shrink: f32,
}

impl Window<'_> {
    pub(crate) fn along(&self, line: &ReadLine) -> Vec<Slope> {
        let [a, b, c, d] = line.corners;
        let length = c[0] - a[0];
        if length < number::SHORTEST_LINE * self.boxes {
            return Vec::new();
        }
        let step = number::STEP_ALONG_LINE * self.boxes * self.shrink;
        let steps = ((length / step) as usize).max(1);
        let inset = number::INSET * self.half_width();
        (0..=steps)
            .map(|k| {
                let t = k as f32 / steps as f32;
                let x = (a[0] + length * t).clamp(a[0] + inset, (c[0] - inset).max(a[0] + inset));
                let y = (a[1] + d[1]) * 0.5 * (1.0 - t) + (b[1] + c[1]) * 0.5 * t;
                self.measure([x, y])
            })
            .collect()
    }

    fn half_width(&self) -> f32 {
        number::HALF_WIDTH * self.boxes * self.shrink
    }

    fn measure(&self, at: [f32; 2]) -> Slope {
        let coarse: Vec<(f32, f32)> = (-number::SLOPE_STEPS..=number::SLOPE_STEPS)
            .map(|k| f32::from(k) * number::SLOPE_STEP)
            .map(|slope| (slope, self.sharpness(at, slope)))
            .collect();
        let usual = middle(coarse.iter().map(|x| x.1).collect());
        let best = coarse.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        let around = best.map_or(0.0, |x| x.0);
        let (slope, sharpness) = (-number::FINE_SLOPE_STEPS..=number::FINE_SLOPE_STEPS)
            .map(|k| around + f32::from(k) * number::FINE_SLOPE_STEP)
            .map(|slope| (slope, self.sharpness(at, slope)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((around, 0.0));
        let weight = (sharpness / usual.max(1e-6) - 1.0).clamp(0.0, number::MOST_WEIGHT);
        Slope { at, slope, weight }
    }

    /// How sharp the rows of dark and light are when read at a slope.
    fn sharpness(&self, at: [f32; 2], slope: f32) -> f32 {
        let half_height = number::HALF_HEIGHT * self.boxes * self.shrink.sqrt();
        let rows = (2.0 * half_height) as usize;
        let profile: Vec<f32> = (0..rows)
            .map(|row| self.row(at, slope, row as f32 - half_height))
            .collect();
        profile.windows(3).map(|w| (w[2] - w[0]).powi(2)).sum()
    }

    fn row(&self, [x, y]: [f32; 2], slope: f32, down: f32) -> f32 {
        let (width, height) = (self.ink.width, self.ink.height);
        let half = self.half_width();
        let (mut along, mut sum, mut count) = (-half, 0.0, 0.0);
        while along < half {
            let (px, py) = (x + along, y + down + slope * along);
            if px >= 0.0 && py >= 0.0 && px < width as f32 && py < height as f32 {
                let dark = self.ink.dark[py as usize * width + px as usize];
                sum += dark.clamp(0.0, number::DARKEST_COUNTED);
            }
            count += 1.0;
            along += 2.0;
        }
        sum / count
    }
}
