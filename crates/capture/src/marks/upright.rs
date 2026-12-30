use super::baseline::TextLine;
use super::ink::Ink;
use super::numbers::upright as number;
use super::quantile::middle;

/// A thin stroke that stands upright outside the print: a straight line fit
/// of columns against rows.
pub(crate) struct Upright {
    pub(crate) top: f32,
    pub(crate) foot: f32,
    mean: [f32; 2],
    slope: f32,
    /// The share of its rows that show the stroke.
    pub(crate) fill: f32,
}

impl Upright {
    pub(crate) fn column(&self, row: f32) -> f32 {
        self.mean[0] + self.slope * (row - self.mean[1])
    }

    pub(crate) fn height(&self) -> f32 {
        self.foot - self.top
    }
}

/// The straight upright strokes of a picture, `letter` high small letters.
pub(crate) fn uprights(ink: &Ink, lines: &[TextLine], letter: f32) -> Vec<Upright> {
    let mut hits = hits(ink, &print_mask(ink, lines), letter);
    let reach = (number::REACH * letter) as usize;
    let size = [ink.width, ink.height];
    let mut found = Vec::new();
    for start in 0..hits.len() {
        if found.len() >= number::MOST {
            break;
        }
        if hits[start] {
            let pixels = component(&mut hits, size, start, reach);
            found.extend(straight(&pixels, letter));
        }
    }
    found
}

/// The pixels that the print of the lines covers.
fn print_mask(ink: &Ink, lines: &[TextLine]) -> Vec<bool> {
    let mut mask = vec![false; ink.width * ink.height];
    for line in lines {
        let [from, to] = number::PRINT_ROWS.map(|v| v * line.letter);
        for (u, v) in columns(line).flat_map(|u| steps(from, to).map(move |v| (u, v))) {
            let [x, y] = line.point(u, v);
            let inside = x >= 0.0 && y >= 0.0;
            if inside && (x as usize) < ink.width && (y as usize) < ink.height {
                mask[y as usize * ink.width + x as usize] = true;
            }
        }
    }
    mask
}

/// The places along a line that its words cover, the outer ends drawn in.
fn columns(line: &TextLine) -> impl Iterator<Item = f32> + '_ {
    let last = line.words.len().saturating_sub(1);
    line.words.iter().enumerate().flat_map(move |(i, &[a, b])| {
        let from = if i == 0 {
            a + number::FIRST_INSET * line.letter
        } else {
            a
        };
        let to = if i == last {
            b - number::LAST_INSET * line.letter
        } else {
            b
        };
        steps(from, to)
    })
}

fn steps(from: f32, to: f32) -> impl Iterator<Item = f32> {
    let count = ((to - from) / number::MASK_STEP).ceil().max(0.0) as usize;
    (0..count).map(move |k| from + k as f32 * number::MASK_STEP)
}

/// Pixels outside the print that are darker than both sides of them, over
/// some rows.
fn hits(ink: &Ink, print: &[bool], letter: f32) -> Vec<bool> {
    let side = (number::SIDE * letter).round().max(number::NARROWEST_SIDE) as usize;
    let half = (number::ROWS * letter).round() as usize;
    let level = columns_of_rows(ink, half);
    let threshold = (number::NOISE_GAIN * ink.noise).max(number::FAINTEST);
    let width = ink.width;
    (0..level.len())
        .map(|i| {
            let x = i % width;
            if x <= side || x + side + 1 >= width || print[i] {
                return false;
            }
            let here = (level[i - 1] + level[i] + level[i + 1]) / 3.0;
            here - level[i - side].max(level[i + side]) > threshold
        })
        .collect()
}

/// The mean darkness of the rows around each pixel, in its column.
fn columns_of_rows(ink: &Ink, half: usize) -> Vec<f32> {
    let (width, height) = (ink.width, ink.height);
    let mut level = vec![0.0; width * height];
    let rows = 2 * half + 1;
    let dark = |i: usize| ink.dark[i].min(number::DARKEST_COUNTED);
    for x in 0..width {
        let mut sum = 0.0;
        for y in 0..height {
            sum += dark(y * width + x);
            sum -= y.checked_sub(rows).map_or(0.0, |up| dark(up * width + x));
            if let Some(centre) = (y + 1).checked_sub(rows) {
                level[(centre + half) * width + x] = sum / rows as f32;
            }
        }
    }
    level
}

/// Takes the pixels that hang together with one, across a short break too.
fn component(
    hits: &mut [bool],
    [width, height]: [usize; 2],
    start: usize,
    reach: usize,
) -> Vec<[usize; 2]> {
    let mut open = vec![[start % width, start / width]];
    let mut taken = Vec::new();
    hits[start] = false;
    while let Some([x, y]) = open.pop() {
        taken.push([x, y]);
        let rows = y.saturating_sub(reach)..(y + reach + 1).min(height);
        let near = rows.flat_map(|row| {
            let columns = x.saturating_sub(1)..(x + 2).min(width);
            columns.map(move |column| [column, row])
        });
        for [column, row] in near {
            if std::mem::take(&mut hits[row * width + column]) {
                open.push([column, row]);
            }
        }
    }
    taken
}

/// The stroke that a set of pixels forms, if it is tall, unbroken and
/// straight enough.
fn straight(pixels: &[[usize; 2]], letter: f32) -> Option<Upright> {
    let top = pixels.iter().map(|p| p[1]).min()?;
    let foot = pixels.iter().map(|p| p[1]).max()?;
    let tall = (foot - top) as f32;
    if tall < number::LEAST_HEIGHT * letter {
        return None;
    }
    let mut rows = vec![(0.0, 0.0); foot - top + 1];
    for &[x, y] in pixels {
        rows[y - top].0 += x as f32;
        rows[y - top].1 += 1.0;
    }
    let points: Vec<[f32; 2]> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.1 > 0.0)
        .map(|(i, row)| [row.0 / row.1, (i + top) as f32])
        .collect();
    let mut upright = fit(&points, [top as f32, foot as f32]);
    upright.fill = points.len() as f32 / rows.len() as f32;
    let off = points.iter().map(|p| (p[0] - upright.column(p[1])).abs());
    let bent = middle(off.collect()) > number::BEND_OF_HEIGHT * tall + number::BEND * letter;
    let good = upright.fill >= number::FILL && upright.slope.abs() <= number::LEAN && !bent;
    good.then_some(upright)
}

fn fit(points: &[[f32; 2]], [top, foot]: [f32; 2]) -> Upright {
    let count = points.len() as f32;
    let mean: [f32; 2] = std::array::from_fn(|k| points.iter().map(|p| p[k]).sum::<f32>() / count);
    let spread: f32 = points.iter().map(|p| (p[1] - mean[1]).powi(2)).sum();
    let along: f32 = points
        .iter()
        .map(|p| (p[1] - mean[1]) * (p[0] - mean[0]))
        .sum();
    Upright {
        top,
        foot,
        mean,
        slope: along / spread.max(1.0),
        fill: 0.0,
    }
}
