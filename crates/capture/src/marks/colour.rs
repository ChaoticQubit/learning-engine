use super::ink::Ink;
use super::numbers::word as number;
use super::quantile::middle;
use super::reading::Corners;

/// The colour of the print of one word and of the paper around it.
#[derive(Clone, Copy)]
pub(crate) struct Colours {
    /// Red against blue and against green, of the darkest pixels.
    pub(crate) print: [f32; 2],
    /// Red against blue and against green, of the bright pixels, as ratios.
    pub(crate) tint: [f32; 2],
    /// The paper against the paper of the page, 0 black and 1 as bright.
    pub(crate) paper: f32,
}

impl Colours {
    pub(crate) fn of(ink: &Ink, corners: &Corners, white: f32) -> Self {
        let mut pixels = inside(ink, corners);
        pixels.sort_by(|a, b| ink.colour[*a][1].total_cmp(&ink.colour[*b][1]));
        let darkest = &pixels[..pixels.len() / 8 + 1];
        let [r, g, b] = middle_colour(ink, darkest);
        let [from, to] = number::BRIGHT_PIXELS;
        let count = pixels.len();
        let bright = &pixels[count * from / 20..count * to / 20];
        let [red, green, blue] = middle_colour(ink, bright);
        Self {
            print: [r - b, r - g],
            tint: [(red / blue).ln(), (red / green).ln()],
            paper: middle(across(ink, corners)).max(beside(ink, corners)) / white,
        }
    }
}

/// Red against blue and green against white, of the pixels of a stroke.
pub(crate) fn of_stroke(ink: &Ink, pixels: &[usize]) -> [f32; 2] {
    if pixels.is_empty() {
        return [0.0, 0.0];
    }
    let channel = |c: usize| {
        let against = pixels.iter().map(|&k| ink.colour[k][c] / ink.paper[k][c]);
        middle(against.collect())
    };
    [channel(0) - channel(2), 1.0 - channel(1)]
}

fn middle_colour(ink: &Ink, pixels: &[usize]) -> [f32; 3] {
    std::array::from_fn(|c| middle(pixels.iter().map(|&k| ink.colour[k][c]).collect()))
}

/// Pixels on an even grid over the four corners of a word.
fn inside(ink: &Ink, [a, b, c, d]: &Corners) -> Vec<usize> {
    let [most_across, most_down] = number::MOST_SAMPLES;
    let across = ((b[0] - a[0]).abs() as usize).clamp(number::FEWEST_SAMPLES, most_across);
    let down = ((d[1] - a[1]).abs() as usize).clamp(number::FEWEST_SAMPLES, most_down);
    (0..across * down)
        .map(|i| {
            let s = ((i / down) as f32 + 0.5) / across as f32;
            let t = ((i % down) as f32 + 0.5) / down as f32;
            let mix = |k: usize| {
                let top = a[k] * (1.0 - s) + b[k] * s;
                let foot = d[k] * (1.0 - s) + c[k] * s;
                top * (1.0 - t) + foot * t
            };
            ink.pixel(mix(0), mix(1))
        })
        .collect()
}

/// The green of the pixels of the box from one corner to the opposite one.
fn across(ink: &Ink, corners: &Corners) -> Vec<f32> {
    let [a, _, c, _] = corners;
    let columns = number::PAPER_SAMPLES[0];
    let place = |column| a[0] + (c[0] - a[0]) * (column as f32 + 0.5) / columns as f32;
    let columns = (0..columns).map(place);
    columns.flat_map(|x| column(ink, corners, x)).collect()
}

/// The green just before and just after the word, the darker of the two. Thick
/// print can fill more than half of a box, but not the gap to the next word.
fn beside(ink: &Ink, corners: &Corners) -> f32 {
    let [a, _, c, _] = corners;
    let gap = (c[1] - a[1]) * number::BESIDE;
    let paper = |x| middle(column(ink, corners, x).collect());
    paper(a[0] - gap).min(paper(c[0] + gap))
}

/// The green at `x` from the top of the box to its foot.
fn column(ink: &Ink, [a, _, c, _]: &Corners, x: f32) -> impl Iterator<Item = f32> {
    let rows = number::PAPER_SAMPLES[1];
    let place = move |row| a[1] + (c[1] - a[1]) * (row as f32 + 0.5) / rows as f32;
    (0..rows).map(move |row| ink.colour[ink.pixel(x, place(row))][1])
}
