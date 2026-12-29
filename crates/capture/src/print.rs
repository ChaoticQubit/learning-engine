use contract::{Grey, Picture};

use crate::Thresholds;

/// A frame made small and smoothed, each pixel less the mean of its own line
/// around it. Smoothing lets it match when it lies half a pixel off. The mean
/// takes away light, shadows and the dark bands of lines of text.
#[derive(Clone)]
pub(crate) struct Print {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) values: Vec<f32>,
}

impl Print {
    pub(crate) fn of(frame: &Picture<Grey>, limits: &Thresholds) -> Self {
        let longest = frame.width().max(frame.height());
        let block = to_usize((longest / limits.compared_side.max(1)).max(1));
        let across = to_usize(frame.width());
        let width = across / block;
        let height = to_usize(frame.height()) / block;
        let small = reduced(frame.pixels(), across, (width, height), block);
        let values = smoothed(&small, width.max(1))
            .chunks_exact(width.max(1))
            .flat_map(|line| without_mean(line, limits.line_window))
            .collect();
        Self {
            width,
            height,
            values,
        }
    }
}

fn to_usize(side: u32) -> usize {
    usize::try_from(side).unwrap_or(usize::MAX)
}

/// The mean of each square of `block` by `block` pixels.
fn reduced(pixels: &[u8], across: usize, size: (usize, usize), block: usize) -> Vec<f32> {
    let (width, height) = size;
    let mut sums = vec![0_u32; width * height];
    for (y, line) in pixels.chunks_exact(across).take(height * block).enumerate() {
        let start = y / block * width;
        let into = &mut sums[start..start + width];
        for (sum, run) in into.iter_mut().zip(line.chunks_exact(block)) {
            *sum += run.iter().map(|&pixel| u32::from(pixel)).sum::<u32>();
        }
    }
    let area = (block * block) as f32;
    sums.into_iter().map(|sum| sum as f32 / area).collect()
}

/// Each pixel weighed with its neighbours, one to two to one, both ways.
fn smoothed(values: &[f32], width: usize) -> Vec<f32> {
    let lines: Vec<f32> = values
        .chunks_exact(width)
        .flat_map(|line| (0..width).map(|x| weighed(line, x, 1)))
        .collect();
    (0..lines.len())
        .map(|at| weighed(&lines, at, width))
        .collect()
}

fn weighed(values: &[f32], at: usize, step: usize) -> f32 {
    let before = values[at.checked_sub(step).unwrap_or(at)];
    let after = *values.get(at + step).unwrap_or(&values[at]);
    (before + 2.0 * values[at] + after) / 4.0
}

fn without_mean(line: &[f32], half: usize) -> impl Iterator<Item = f32> + '_ {
    line.iter().enumerate().map(move |(x, &value)| {
        let from = x.saturating_sub(half);
        let around = &line[from..(x + half + 1).min(line.len())];
        value - around.iter().sum::<f32>() / around.len() as f32
    })
}
