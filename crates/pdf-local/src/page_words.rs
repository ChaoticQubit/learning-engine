use contract::{CharRange, Rect};
use gateway_pdf::{PageWords, PdfError, Word};
use hayro::hayro_interpret::InterpreterCache;
use hayro::hayro_syntax::page::Page;

use crate::join::{Joined, join};
use crate::reading::letters;

/// The text of a page and where each of its words is shown.
pub(crate) fn page_words<'a>(
    page: &'a Page<'a>,
    cache: &InterpreterCache<'a>,
) -> Result<PageWords, PdfError> {
    let (width, height) = page.render_dimensions();
    let (width, height) = (f64::from(width), f64::from(height));
    let mut text = String::new();
    let mut words = Vec::new();
    let mut length = 0;
    let mut before: Option<Joined> = None;
    for joined in join(letters(page, cache)) {
        let Some(place) = place(&joined, width, height) else {
            continue;
        };
        if let Some(before) = &before {
            let same = before.shares_line(&joined);
            text.push(if same { ' ' } else { '\n' });
            length += 1;
        }
        let start = length;
        length += u32::try_from(joined.text.chars().count()).map_err(|_| PdfError::Failed)?;
        let range = CharRange::new(start, length).map_err(|_| PdfError::Failed)?;
        text.push_str(&joined.text);
        words.push(Word { range, place });
        before = Some(joined);
    }
    PageWords::new(text, words).map_err(|_| PdfError::Failed)
}

/// The box of a word as a fraction of the page, cut to the page. `None` if
/// nothing of it is left.
fn place(word: &Joined, width: f64, height: f64) -> Option<Rect> {
    let across = |x: f64| (x / width).clamp(0.0, 1.0);
    let down = |y: f64| (y / height).clamp(0.0, 1.0);
    let area = word.area;
    Rect::new(
        across(area.x0),
        down(area.y0),
        across(area.x1),
        down(area.y1),
    )
    .ok()
}
