/// A box in pixels of the picture, or in points of the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Area {
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) right: f32,
    pub(crate) bottom: f32,
}

impl Area {
    pub(crate) fn of(frame: gateway_pdf::Frame) -> Self {
        Self {
            left: frame.left(),
            top: frame.top(),
            right: frame.right(),
            bottom: frame.bottom(),
        }
    }

    pub(crate) fn around(points: [[f32; 2]; 4]) -> Self {
        let [first, ..] = points;
        let start = Self {
            left: first[0],
            top: first[1],
            right: first[0],
            bottom: first[1],
        };
        points.iter().fold(start, |held, &[x, y]| {
            held.with(Self {
                left: x,
                top: y,
                right: x,
                bottom: y,
            })
        })
    }

    pub(crate) fn with(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub(crate) fn grown(self, across: f32, down: f32) -> Self {
        Self {
            left: self.left - across,
            top: self.top - down,
            right: self.right + across,
            bottom: self.bottom + down,
        }
    }

    pub(crate) fn overlaps(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    pub(crate) fn middle(self) -> (f32, f32) {
        (
            f32::midpoint(self.left, self.right),
            f32::midpoint(self.top, self.bottom),
        )
    }
}
