use contract::PageSize;

/// How much longer than wide a sheet of A4 is, taken where no size is told.
const PAPER: f64 = 1.414;

/// A place in a book: a page, and how far down it in parts of its height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub page: u32,
    pub down: f64,
}

/// The pages of a book under each other, all of one width, with a gap under
/// each. Heights are kept as parts of the width, so that any width lays out.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    /// The heights of the pages above each one, and of all pages at the end.
    above: Vec<f64>,
}

impl Column {
    pub fn new(sizes: &[PageSize], count: u32) -> Self {
        let mut above = vec![0.0];
        let mut sum = 0.0;
        for page in 0..count {
            let size = usize::try_from(page).ok().and_then(|at| sizes.get(at));
            sum += size.map_or(PAPER, shape);
            above.push(sum);
        }
        Self { above }
    }

    pub fn count(&self) -> u32 {
        u32::try_from(self.above.len().saturating_sub(1)).unwrap_or(u32::MAX)
    }

    /// The height of the pages above `page`, as a part of the width.
    pub fn above(&self, page: u32) -> f64 {
        let at = usize::try_from(page).unwrap_or(usize::MAX);
        let last = self.above.last().copied().unwrap_or(0.0);
        self.above.get(at).copied().unwrap_or(last)
    }

    /// The height of `page` as a part of its width.
    pub fn ratio(&self, page: u32) -> f64 {
        self.above(page.saturating_add(1)) - self.above(page)
    }

    pub fn top(&self, page: u32, width: f64, gap: f64) -> f64 {
        self.above(page) * width + f64::from(page) * gap
    }

    /// The page at the height `y`; a gap belongs to the page over it.
    pub fn spot(&self, y: f64, width: f64, gap: f64) -> Position {
        let (mut first, mut after) = (0, self.count());
        while after - first > 1 {
            let middle = first + (after - first) / 2;
            match self.top(middle, width, gap) <= y {
                true => first = middle,
                false => after = middle,
            }
        }
        let height = self.ratio(first) * width;
        let down = (y - self.top(first, width, gap)) / height;
        Position {
            page: first,
            down: if down.is_finite() {
                down.clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }

    pub fn height_of(&self, spot: Position, width: f64, gap: f64) -> f64 {
        self.top(spot.page, width, gap) + spot.down * self.ratio(spot.page) * width
    }
}

fn shape(size: &PageSize) -> f64 {
    let ratio = f64::from(size.height) / f64::from(size.width);
    match ratio.is_nan() {
        true => PAPER,
        false => ratio.clamp(0.1, 10.0),
    }
}
