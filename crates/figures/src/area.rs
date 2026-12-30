use gateway_pdf::Frame;

/// A box on a page that the finder computes with, in points from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    pub fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn of(frame: &Frame) -> Self {
        Self::new(frame.left(), frame.top(), frame.right(), frame.bottom())
    }

    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn size(&self) -> f32 {
        self.width() * self.height()
    }

    pub fn middle(&self) -> (f32, f32) {
        (
            (self.left + self.right) / 2.0,
            (self.top + self.bottom) / 2.0,
        )
    }

    pub fn holds(&self, (across, down): (f32, f32)) -> bool {
        (self.left..=self.right).contains(&across) && (self.top..=self.bottom).contains(&down)
    }

    pub fn union(self, other: Self) -> Self {
        Self::new(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }

    /// The share of this area that lies in `other`.
    pub fn share_in(&self, other: &Self) -> f32 {
        let wide = self.right.min(other.right) - self.left.max(other.left) + 0.001;
        let high = self.bottom.min(other.bottom) - self.top.max(other.top) + 0.001;
        let all = (self.width() + 0.001) * (self.height() + 0.001);
        wide.max(0.0) * high.max(0.0) / all
    }

    /// How much two areas share from left to right.
    pub fn shared(&self, other: &Self) -> f32 {
        (self.right.min(other.right) - self.left.max(other.left)).max(0.0)
    }

    /// The gap across and the gap down, each 0 if there is none.
    pub fn apart(&self, other: &Self) -> (f32, f32) {
        let across = (other.left - self.right).max(self.left - other.right);
        let down = (other.top - self.bottom).max(self.top - other.bottom);
        (across.max(0.0), down.max(0.0))
    }
}
