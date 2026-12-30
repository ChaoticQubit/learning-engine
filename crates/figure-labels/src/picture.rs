use gateway_pdf::Frame;

use crate::Drawn;
use crate::area::Area;

/// The pixels of a drawn picture, and how they lie on the page.
#[derive(Clone, Copy)]
pub(crate) struct Sides {
    pub(crate) wide: f32,
    pub(crate) high: f32,
    frame: Frame,
}

impl Sides {
    /// The height is rounded as `gateway_pdf::Part::on` rounds it.
    pub(crate) fn of(drawn: Drawn) -> Self {
        let frame = drawn.frame;
        let across = f64::from(frame.right() - frame.left());
        let down = f64::from(frame.bottom() - frame.top());
        let high = (f64::from(drawn.width) * down / across).round().max(1.0);
        Self {
            wide: drawn.width as f32,
            high: high as f32,
            frame,
        }
    }

    fn pixels_of_a_point(self) -> (f32, f32) {
        (
            self.wide / (self.frame.right() - self.frame.left()),
            self.high / (self.frame.bottom() - self.frame.top()),
        )
    }

    /// The pixels of so many points across the page.
    pub(crate) fn pixels(self, points: f32) -> f32 {
        points * self.pixels_of_a_point().0
    }

    /// What of the area lies in the picture, on the page.
    pub(crate) fn on_page(self, area: Area) -> Option<Frame> {
        let (across, down) = self.pixels_of_a_point();
        let frame = self.frame;
        Frame::new(
            frame.left() + area.left.max(0.0) / across,
            frame.top() + area.top.max(0.0) / down,
            (frame.left() + area.right / across).min(frame.right()),
            (frame.top() + area.bottom / down).min(frame.bottom()),
        )
    }

    pub(crate) fn in_picture(self, place: Frame) -> Area {
        let (across, down) = self.pixels_of_a_point();
        let frame = self.frame;
        Area {
            left: (place.left() - frame.left()) * across,
            top: (place.top() - frame.top()) * down,
            right: (place.right() - frame.left()) * across,
            bottom: (place.bottom() - frame.top()) * down,
        }
    }
}
