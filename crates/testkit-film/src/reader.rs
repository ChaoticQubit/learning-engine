use gateway_ocr::{Corners, Languages, Line, OcrError, Pixels, Reading, Span, TextReader};

use super::layout::{self, HEIGHT, LETTER, LINES, WIDTH, WORDS};

/// Reads a still of a drawn page: which page it is from the shade of its
/// paper, and its words from where they are drawn.
#[derive(Debug, Default)]
pub struct DrawnReader;

impl TextReader for DrawnReader {
    fn read(&self, pixels: Pixels<'_>, _languages: &Languages) -> Result<Reading, OcrError> {
        let Pixels::Colour(picture) = pixels else {
            return Err(OcrError::Unreadable);
        };
        let at = (10 * picture.width() + picture.width() - 10) as usize * 4;
        let shade = picture.pixels()[at];
        if shade >= 245 {
            return Ok(Reading::default());
        }
        let page = u32::from(shade.saturating_sub(179) / 3);
        let size = (picture.width(), picture.height());
        let lines: Result<Vec<Line>, _> = (0..LINES).map(|line| read(page, line, size)).collect();
        Reading::new(lines?).map_err(|_| OcrError::Failed)
    }
}

fn read(page: u32, line: u32, size: (u32, u32)) -> Result<Line, OcrError> {
    let words = (0..WORDS).map(|number| {
        let text = layout::word(page, line, number);
        let corners = corners(line, layout::columns(page, line, number), size)?;
        Span::word(text, corners, 1.0).map_err(|_| OcrError::Failed)
    });
    let words: Vec<Span> = words.collect::<Result<_, _>>()?;
    let across = (
        layout::columns(page, line, 0).0,
        layout::columns(page, line, WORDS - 1).1,
    );
    let text: Vec<&str> = words.iter().map(Span::text).collect();
    let whole = Span::line(text.join(" "), corners(line, across, size)?, 1.0);
    Ok(Line::new(whole.map_err(|_| OcrError::Failed)?, words))
}

fn corners(line: u32, across: (u32, u32), size: (u32, u32)) -> Result<Corners, OcrError> {
    let scale = [size.0 as f32 / WIDTH as f32, size.1 as f32 / HEIGHT as f32];
    let base = layout::baseline(line);
    let [left, right] = [across.0, across.1].map(|x| x as f32 * scale[0]);
    let [top, bottom] = [base - LETTER * 9 / 5, base + LETTER * 3 / 5].map(|y| y as f32 * scale[1]);
    let points = [[left, top], [right, top], [right, bottom], [left, bottom]];
    Corners::fitted(points, size.0, size.1).map_err(|_| OcrError::Failed)
}
