use contract::PageView;

/// Room kept before the text when a wide page is scrolled to it.
const MARGIN: f64 = 8.0;
const STEP: f64 = 200.0;

/// The longer side of the picture to ask for, for a page shown `width` points
/// wide, `tall` times as high, with `ratio` pixels to a point. Rounded up, so
/// that pictures are reused.
pub fn picture_side(width: f64, ratio: f64, tall: f64) -> u32 {
    let side = (width * ratio * tall.max(1.0) / STEP).ceil() * STEP;
    side.max(600.0).clamp(600.0, 3000.0) as u32
}

/// How far to scroll a page shown `width` points wide, so that its text
/// starts at the edge. One word in twenty may stand further left, such as a
/// stamp down the side.
pub fn text_scroll(page: &PageView, width: f64) -> f64 {
    let mut lefts: Vec<f64> = page.words.iter().map(|word| word.place.left()).collect();
    lefts.sort_by(f64::total_cmp);
    let start = lefts.get(lefts.len() / 20).copied().unwrap_or(0.0);
    (start * width - MARGIN).max(0.0)
}

/// The index of the page a learner typed, in a book of `count` pages.
pub fn page_number(typed: &str, count: u32) -> Option<u32> {
    let number = typed.trim().parse::<u32>().ok()?;
    (number >= 1 && number <= count).then(|| number - 1)
}
