use super::baseline::TextLine;
use super::ink::Ink;
use super::numbers::track as number;

/// A line followed along the foot of a line of text: how far below the letters
/// it runs at each column, and how much of a line shows there.
pub(crate) struct Track {
    pub(crate) start: f32,
    pub(crate) depth: Vec<f32>,
    pub(crate) strength: Vec<f32>,
}

impl Track {
    /// The column at a place along the line.
    pub(crate) fn column(&self, u: f32) -> usize {
        ((u - self.start).max(0.0) as usize).min(self.depth.len().saturating_sub(1))
    }
}

/// The darkest thin line between the letters and the next line of text.
pub(crate) fn stroke_below(ink: &Ink, line: &TextLine, to: f32) -> Track {
    let letter = line.letter;
    let step = number::DOWN_STEP;
    let side = (number::SIDE * letter).max(number::NARROWEST_SIDE);
    let pad = (side / step).ceil() as usize + 2;
    let (top, rows) = band(letter, [number::FROM, to]);
    let columns = sample(ink, line, top - pad as f32 * step, rows + 2 * pad);
    let side = (side / step) as usize;
    let half = ((letter * number::ALONG) as usize).max(1);
    let thin: Vec<Vec<f32>> = (0..columns.len())
        .map(|i| {
            let near = &columns[i.saturating_sub(half)..(i + half + 1).min(columns.len())];
            let level = |k: usize| {
                let three = near.iter().map(|c| (c[k - 1] + c[k] + c[k + 1]) / 3.0);
                three.sum::<f32>() / near.len() as f32
            };
            let response = |k: usize| {
                let here = level(k);
                (here - level(k - side)).min(here - level(k + side))
            };
            (pad..rows + pad).map(response).collect()
        })
        .collect();
    follow(line, top, &thin, (number::CLIP, number::BEND_COST))
}

/// The darkest line right at the foot of the letters.
pub(crate) fn dark_near_baseline(ink: &Ink, line: &TextLine) -> Track {
    let (top, rows) = band(line.letter, [number::NEAR_FROM, number::NEAR_TO]);
    let columns = sample(ink, line, top, rows);
    let clip = [0.0, number::NEAR_CLIP];
    follow(line, top, &columns, (clip, number::NEAR_BEND_COST))
}

/// The first row and the number of rows between two depths in letter heights.
fn band(letter: f32, [from, to]: [f32; 2]) -> (f32, usize) {
    let (top, bottom) = (from * letter, to * letter);
    (top, (((bottom - top) / number::DOWN_STEP) as usize).max(1))
}

fn sample(ink: &Ink, line: &TextLine, top: f32, rows: usize) -> Vec<Vec<f32>> {
    let start = -number::PAST_ENDS * line.letter;
    let columns = (line.length - 2.0 * start) as usize;
    (0..columns)
        .map(|i| {
            let u = start + i as f32;
            let dark = (0..rows).map(|k| {
                let [x, y] = line.point(u, top + k as f32 * number::DOWN_STEP);
                ink.at(x, y)
            });
            dark.collect()
        })
        .collect()
}

fn follow(line: &TextLine, top: f32, values: &[Vec<f32>], shape: ([f32; 2], f32)) -> Track {
    let ([low, high], cost) = shape;
    let clipped: Vec<Vec<f32>> = values
        .iter()
        .map(|column| column.iter().map(|v| v.clamp(low, high)).collect())
        .collect();
    let path = best_path(&clipped, cost);
    let depth = path.iter().map(|&k| top + k as f32 * number::DOWN_STEP);
    Track {
        start: -number::PAST_ENDS * line.letter,
        depth: depth.collect(),
        strength: path.iter().zip(values).map(|(&k, c)| c[k]).collect(),
    }
}

/// The row in each column of the path that collects the most, where a step up
/// or down costs. All columns have the same number of rows.
pub(crate) fn best_path(columns: &[Vec<f32>], cost: f32) -> Vec<usize> {
    let Some(first) = columns.first() else {
        return Vec::new();
    };
    let mut score = first.clone();
    let mut from = Vec::with_capacity(columns.len());
    from.push(vec![0; score.len()]);
    for column in &columns[1..] {
        let (next, steps): (Vec<f32>, Vec<usize>) = column
            .iter()
            .enumerate()
            .map(|(k, value)| {
                let (best, row) = arrive(&score, k, cost);
                (best + value, row)
            })
            .unzip();
        score = next;
        from.push(steps);
    }
    let last = score.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1));
    let mut row = last.map_or(0, |x| x.0);
    let mut path: Vec<usize> = from
        .iter()
        .rev()
        .map(|steps| {
            let here = row;
            row = steps[here];
            here
        })
        .collect();
    path.reverse();
    path
}

fn arrive(score: &[f32], row: usize, cost: f32) -> (f32, usize) {
    let near = row.saturating_sub(1)..(row + 2).min(score.len());
    let arrivals = near.map(|k| (score[k] - cost * k.abs_diff(row) as f32, k));
    arrivals.fold(
        (f32::MIN, row),
        |best, next| {
            if next.0 > best.0 { next } else { best }
        },
    )
}
