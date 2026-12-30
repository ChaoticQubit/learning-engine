use gateway_pdf::{Frame, Mark};

use crate::area::Area;
use crate::lines::Line;
use crate::sheet::Sheet;
use crate::words::start;

/// A quarter turn that brings a page that lies on its side upright.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Turn {
    /// The text of the page runs down it.
    Down,
    /// The text of the page runs up it.
    Up,
}

impl Turn {
    /// The turns a page needs: those for which it has a line that starts like
    /// a caption.
    pub(crate) fn of(sheet: &Sheet) -> impl Iterator<Item = Self> {
        let both = [(Self::Down, 1.0), (Self::Up, -1.0)];
        both.into_iter().filter_map(|(turn, way)| {
            let written = |line: &Line| line.along.1 * way > 0.95 && start(&line.text).is_some();
            sheet.lines.iter().any(written).then_some(turn)
        })
    }

    fn point(self, (x, y): (f32, f32), (width, height): (f32, f32)) -> (f32, f32) {
        match self {
            Self::Down => (y, width - x),
            Self::Up => (height - y, x),
        }
    }

    fn point_back(self, (x, y): (f32, f32), (width, height): (f32, f32)) -> (f32, f32) {
        match self {
            Self::Down => (width - y, x),
            Self::Up => (y, height - x),
        }
    }

    /// An area of the page as it lies, in the turned page.
    pub(crate) fn area(self, area: Area, size: (f32, f32)) -> Area {
        let one = self.point((area.left, area.top), size);
        let other = self.point((area.right, area.bottom), size);
        cornered(one, other)
    }

    /// An area of the turned page, where it lies on the page. `size` is that
    /// of the page as it lies.
    pub(crate) fn back(self, area: Area, size: (f32, f32)) -> Area {
        let one = self.point_back((area.left, area.top), size);
        let other = self.point_back((area.right, area.bottom), size);
        cornered(one, other)
    }

    pub(crate) fn sheet(self, sheet: &Sheet) -> Sheet {
        let size = sheet.size;
        let lines = sheet.lines.iter().map(|line| {
            let (along_x, along_y) = line.along;
            Line {
                area: self.area(line.area, size),
                along: match self {
                    Self::Down => (along_y, -along_x),
                    Self::Up => (-along_y, along_x),
                },
                origin: self.point(line.origin, size),
                end: self.point(line.end, size),
                ..line.clone()
            }
        });
        let marks = sheet.marks.iter().filter_map(|mark| {
            let area = self.area(Area::of(&mark.frame), size);
            let frame = Frame::new(area.left, area.top, area.right, area.bottom);
            frame.map(|frame| Mark { frame, ..*mark })
        });
        Sheet {
            size: (size.1, size.0),
            lines: lines.collect(),
            marks: marks.collect(),
            scan: sheet.scan,
        }
    }
}

fn cornered(one: (f32, f32), other: (f32, f32)) -> Area {
    Area::new(
        one.0.min(other.0),
        one.1.min(other.1),
        one.0.max(other.0),
        one.1.max(other.1),
    )
}
