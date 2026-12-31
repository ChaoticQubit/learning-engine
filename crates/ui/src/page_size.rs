/// A page narrower than this is on a phone, where two fingers enlarge it.
const NARROW: f64 = 640.0;
/// How far a page on a phone can be enlarged and stay sharp.
const ENLARGED: f64 = 2.0;
const STEP: f64 = 200.0;

/// The longer side of the picture to ask for, for a page shown `width` points
/// wide, `tall` times as high, with `ratio` pixels to a point, and on a phone
/// enlarged. Rounded up, so that pictures are reused.
pub fn picture_side(width: f64, ratio: f64, tall: f64) -> u32 {
    let shown = if width < NARROW {
        width * ENLARGED
    } else {
        width
    };
    let side = (shown * ratio * tall.max(1.0) / STEP).ceil() * STEP;
    side.max(600.0).clamp(600.0, 3000.0) as u32
}

/// The index of the page a learner typed, in a book of `count` pages.
pub fn page_number(typed: &str, count: u32) -> Option<u32> {
    let number = typed.trim().parse::<u32>().ok()?;
    (number >= 1 && number <= count).then(|| number - 1)
}
