use contract::{Grey, Picture};

/// The variance of the Laplacian in the middle of the frame. It is 0 where the
/// middle holds no pixel with four neighbours.
pub(crate) fn sharpness(frame: &Picture<Grey>, parts: usize) -> f64 {
    let width = usize::try_from(frame.width()).unwrap_or(0);
    let height = usize::try_from(frame.height()).unwrap_or(0);
    let pixels = frame.pixels();
    let edge = |side: usize| (side / parts.max(1)).max(1);
    let inner = |side: usize| edge(side)..side.saturating_sub(edge(side));
    let (mut count, mut sum, mut squares) = (0_u64, 0_i64, 0_i64);
    for y in inner(height) {
        for x in inner(width) {
            let at = y * width + x;
            let around = [at - 1, at + 1, at - width, at + width];
            let around: i64 = around.iter().map(|&near| i64::from(pixels[near])).sum();
            let value = around - 4 * i64::from(pixels[at]);
            count += 1;
            sum += value;
            squares += value * value;
        }
    }
    if count == 0 {
        return 0.0;
    }
    let mean = sum as f64 / count as f64;
    squares as f64 / count as f64 - mean * mean
}
