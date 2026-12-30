use std::panic::resume_unwind;

use gateway_pdf::{MOST_LETTERS, MOST_MARKS, MarkKind};
use hayro::kurbo::Rect;

/// The most glyphs, paths, pictures, clips and groups that one page may draw. A
/// form that draws itself more than once would otherwise never end.
const MOST_STEPS: usize = 500_000;

/// Thrown through the library to stop reading a page that has too much on it.
pub(crate) struct TooMuch;

/// What one page draws beside its letters, kept within the limits.
pub(crate) struct Drawn {
    sheet: Rect,
    clips: Vec<Rect>,
    marks: Vec<(MarkKind, Rect)>,
    letters: usize,
    steps: usize,
}

impl Drawn {
    pub(crate) fn on(sheet: Rect) -> Self {
        Self {
            sheet,
            clips: vec![sheet],
            marks: Vec::new(),
            letters: 0,
            steps: 0,
        }
    }

    pub(crate) fn step(&mut self) {
        self.steps += 1;
        stop_past(self.steps, MOST_STEPS);
    }

    /// What is seen of a letter with this box. Hidden ones count for the limit.
    pub(crate) fn letter(&mut self, area: Rect) -> Option<Rect> {
        self.step();
        self.letters += 1;
        stop_past(self.letters, MOST_LETTERS);
        self.seen(area)
    }

    pub(crate) fn mark(&mut self, kind: MarkKind, area: Rect) {
        if let Some(seen) = self.seen(area) {
            stop_past(self.marks.len() + 1, MOST_MARKS);
            self.marks.push((kind, seen));
        }
    }

    pub(crate) fn clip_to(&mut self, area: Rect) {
        self.step();
        let narrowed = self.clip().intersect(area);
        self.clips.push(narrowed);
    }

    pub(crate) fn unclip(&mut self) {
        if self.clips.len() > 1 {
            self.clips.pop();
        }
    }

    pub(crate) fn into_marks(self) -> Vec<(MarkKind, Rect)> {
        self.marks
    }

    /// What of `area` the clip lets through.
    fn seen(&self, area: Rect) -> Option<Rect> {
        let clip = self.clip();
        if clip.is_zero_area() {
            return None;
        }
        within(area, clip)
    }

    fn clip(&self) -> Rect {
        self.clips.last().copied().unwrap_or(self.sheet)
    }
}

/// What of `area` lies in `bounds`. `None` for one that is outside or not finite.
fn within(area: Rect, bounds: Rect) -> Option<Rect> {
    let left = area.x0.max(bounds.x0);
    let top = area.y0.max(bounds.y0);
    let right = area.x1.min(bounds.x1);
    let bottom = area.y1.min(bounds.y1);
    let shown = area.is_finite() && left <= right && top <= bottom;
    shown.then(|| Rect::new(left, top, right, bottom))
}

fn stop_past(count: usize, most: usize) {
    if count > most {
        resume_unwind(Box::new(TooMuch));
    }
}
