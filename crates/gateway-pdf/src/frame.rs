/// A box on a page, in points from the top left of the page as it is shown.
/// A straight line has a box of no height or no width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Frame {
    /// `None` unless the sides are finite, not below 0 and in order.
    pub fn new(left: f32, top: f32, right: f32, bottom: f32) -> Option<Self> {
        let ordered = |from: f32, to: f32| 0.0 <= from && from <= to && to.is_finite();
        (ordered(left, right) && ordered(top, bottom)).then_some(Self {
            left,
            top,
            right,
            bottom,
        })
    }

    pub fn left(&self) -> f32 {
        self.left
    }

    pub fn top(&self) -> f32 {
        self.top
    }

    pub fn right(&self) -> f32 {
        self.right
    }

    pub fn bottom(&self) -> f32 {
        self.bottom
    }
}
