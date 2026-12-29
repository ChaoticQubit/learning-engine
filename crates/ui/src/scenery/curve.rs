use std::fmt::Write;

type Point = (f64, f64);

/// The path of one smooth line through `points`, in the order given.
pub fn smooth(points: &[Point]) -> String {
    let Some(&(x, y)) = points.first() else {
        return String::new();
    };
    let mut path = format!("M{x:.1} {y:.1}");
    let at = |index: usize| points[index.min(points.len() - 1)];
    for index in 0..points.len() - 1 {
        let (before, from) = (at(index.saturating_sub(1)), at(index));
        let (to, after) = (at(index + 1), at(index + 2));
        let out = bend(from, before, to);
        let into = bend(to, after, from);
        let _ = write!(
            path,
            " C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}",
            out.0, out.1, into.0, into.1, to.0, to.1
        );
    }
    path
}

fn bend(at: Point, behind: Point, ahead: Point) -> Point {
    (
        at.0 + (ahead.0 - behind.0) / 6.0,
        at.1 + (ahead.1 - behind.1) / 6.0,
    )
}

/// A hill that rolls around the height `base`, a share of `height`, and is
/// filled down to the ground.
pub fn hill(width: f64, height: f64, base: f64, swing: f64, phase: f64) -> String {
    const PARTS: u8 = 6;
    let points: Vec<Point> = (0..=PARTS)
        .map(|part| {
            let x = f64::from(part) * width / f64::from(PARTS);
            let y = height * base + (f64::from(part) * 1.9 + phase).sin() * swing;
            (x, y)
        })
        .collect();
    format!("{} L{width} {height} L0 {height}z", smooth(&points))
}
