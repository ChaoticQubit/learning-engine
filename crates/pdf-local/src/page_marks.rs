use contract::PageSize;
use gateway_pdf::{Baseline, Frame, Letter, Mark, MarkKind, Marked, PageMarks, PdfError};
use hayro::hayro_interpret::InterpreterCache;
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::Rect;

use crate::drawn::within;
use crate::letters;
use crate::reading::{Everything, everything};

/// The letters of a page and where all else on it is seen.
pub(crate) fn page_marks<'a>(
    page: &'a Page<'a>,
    cache: &InterpreterCache<'a>,
) -> Result<PageMarks, PdfError> {
    let (width, height) = page.render_dimensions();
    let sheet = Rect::new(0.0, 0.0, width.into(), height.into());
    let Some(Everything { letters, marks }) = everything(page, cache, sheet) else {
        return Ok(PageMarks::TooMuch);
    };
    let letters = letters.into_iter().filter_map(|read| letter(read, sheet));
    let marks = marks
        .into_iter()
        .filter_map(|(kind, area)| mark(kind, area));
    let size = PageSize { width, height };
    let marked = Marked::new(size, letters.collect(), marks.collect());
    marked.map(PageMarks::Read).ok_or(PdfError::Failed)
}

fn frame(area: Rect) -> Option<Frame> {
    let side = |at: f64| at as f32;
    Frame::new(side(area.x0), side(area.y0), side(area.x1), side(area.y1))
}

fn mark(kind: MarkKind, area: Rect) -> Option<Mark> {
    frame(area).map(|frame| Mark { kind, frame })
}

/// `None` for a letter that is not on the page or whose numbers are not finite.
fn letter(read: letters::Letter, sheet: Rect) -> Option<Letter> {
    let frame = frame(within(read.area, sheet)?)?;
    let baseline = Baseline {
        start: (read.origin.x as f32, read.origin.y as f32),
        along: (read.along.x as f32, read.along.y as f32),
        advance: read.advance as f32,
    };
    let size = read.em as f32;
    let (start, along) = (baseline.start, baseline.along);
    let numbers = [start.0, start.1, along.0, along.1, baseline.advance, size];
    let finite = numbers.iter().all(|number| number.is_finite());
    finite.then_some(Letter {
        text: read.text,
        frame,
        size,
        baseline,
    })
}
