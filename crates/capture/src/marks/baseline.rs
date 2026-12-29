use super::curve_fit::Profile;
use super::curve_fit::{fit, knots};
use super::ink::Ink;
use super::numbers::{baseline as number, limit, paper};
use super::quantile::middle;
use super::reading::Point;
use super::reading::ReadLine;

/// Lays a curve under each read line, then again with the letter height of the
/// lines around it, so that pencil on the feet of letters does not pull it.
pub(crate) fn lay_all(ink: &Ink, lines: &[ReadLine]) -> Vec<TextLine> {
    let first = lay(ink, lines, &[]);
    let heights: Vec<(f32, f32)> = first
        .iter()
        .filter(|line| line.words.len() > 3)
        .map(|line| (line.origin[1], line.letter))
        .collect();
    lay(ink, lines, &heights)
}

fn lay(ink: &Ink, lines: &[ReadLine], heights: &[(f32, f32)]) -> Vec<TextLine> {
    let read = lines.iter().enumerate();
    read.filter_map(|(source, line)| lay_line(ink, source, line, heights))
        .collect()
}

fn lay_line(ink: &Ink, source: usize, line: &ReadLine, page: &[(f32, f32)]) -> Option<TextLine> {
    let [_, _, end, origin] = line.corners;
    let (dx, dy) = (end[0] - origin[0], end[1] - origin[1]);
    let length = dx.hypot(dy);
    let sides = line.words.iter().map(|word| {
        let [top, _, _, foot] = word.corners;
        (foot[0] - top[0]).hypot(foot[1] - top[1])
    });
    let boxes = middle(sides.collect());
    let small = length < number::SHORTEST_LINE || boxes < number::SHORTEST_LINE;
    let tall = boxes > ink.height as f32 * limit::BOX_OF_HEIGHT;
    if small || tall || dx.abs() < dy.abs() {
        return None;
    }
    let along = [dx / length, dy / length];
    let project = |p: [f32; 2]| (p[0] - origin[0]) * along[0] + (p[1] - origin[1]) * along[1];
    let words = line
        .words
        .iter()
        .map(|word| {
            let [a, b, c, d] = word.corners.map(project);
            [d.min(a), c.max(b)]
        })
        .collect();
    let profile = Profile::new(ink, [origin, along], length, boxes);
    let found = fit(&profile, length, around(page, origin[1], boxes));
    Some(TextLine {
        origin,
        along,
        length,
        curve: found.curve,
        knots: knots(&profile, length, found),
        letter: found.letter,
        words,
        source,
    })
}

/// The usual letter height of the nearest lines, where enough lines are known
/// and the height fits the box of this one.
fn around(page: &[(f32, f32)], y: f32, boxes: f32) -> Option<f32> {
    if page.len() < number::FEWEST_AROUND {
        return None;
    }
    let mut near: Vec<(f32, f32)> = page.iter().map(|x| ((x.0 - y).abs(), x.1)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let usual = middle(near.iter().take(number::MOST_AROUND).map(|x| x.1).collect());
    let own = boxes * paper::LETTER_OF_BOX;
    let [low, high] = number::BELIEVED_AROUND;
    (own <= high * usual && own >= low * usual).then_some(usual)
}

/// A read line of text with the curve that its letters stand on.
pub(crate) struct TextLine {
    pub(crate) origin: Point,
    pub(crate) along: Point,
    pub(crate) length: f32,
    /// Shift, rise and bend of the curve over the length of the line.
    pub(crate) curve: [f32; 3],
    /// What is left of the curve at evenly spaced places.
    pub(crate) knots: Vec<f32>,
    /// The height of the small letters.
    pub(crate) letter: f32,
    /// Where each word starts and ends along the line.
    pub(crate) words: Vec<[f32; 2]>,
    /// Which of the read lines this is.
    pub(crate) source: usize,
}

impl TextLine {
    /// The place `u` along the line and `v` below the letters.
    pub(crate) fn point(&self, u: f32, v: f32) -> Point {
        let down = self.base(u.clamp(0.0, self.length)) + v;
        let [tx, ty] = self.along;
        [
            self.origin[0] + tx * u - ty * down,
            self.origin[1] + ty * u + tx * down,
        ]
    }

    fn base(&self, u: f32) -> f32 {
        let z = u / self.length.max(1.0);
        let [shift, rise, bend] = self.curve;
        shift + rise * z + bend * z * z + self.knot(z)
    }

    fn knot(&self, z: f32) -> f32 {
        if self.knots.len() < 2 {
            return self.knots.first().copied().unwrap_or(0.0);
        }
        let place = z.clamp(0.0, 1.0) * (self.knots.len() - 1) as f32;
        let i = (place as usize).min(self.knots.len() - 2);
        self.knots[i] + (self.knots[i + 1] - self.knots[i]) * (place - i as f32)
    }
}
