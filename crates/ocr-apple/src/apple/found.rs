use gateway_ocr::{Corners, Line, OcrError, Reading, ReadingError, Span};
use objc2_foundation::{NSArray, NSRange};
use objc2_vision::{VNRecognizedText, VNRecognizedTextObservation, VNRectangleObservation};

/// What Vision found, checked like any input. A word or a line whose text or
/// place cannot be right is left out.
pub(super) fn reading(
    results: &NSArray<VNRecognizedTextObservation>,
    size: (u32, u32),
) -> Result<Reading, OcrError> {
    let found = results.to_vec();
    let lines = found.iter().filter_map(|found| line(found, size));
    Reading::new(lines.collect()).map_err(|_| OcrError::TooLarge)
}

fn line(found: &VNRecognizedTextObservation, size: (u32, u32)) -> Option<Line> {
    let best = found.topCandidates(1).firstObject()?;
    let text = best.string().to_string();
    let corners = corners(found, size).ok()?;
    let parts = words(&text);
    let words = parts.filter_map(|(at, length, word)| {
        let place = part(&best, NSRange::new(at, length))?;
        let corners = self::corners(&place, size).ok()?;
        Span::word(word.to_owned(), corners, best.confidence()).ok()
    });
    let words: Vec<_> = words.collect();
    let whole = Span::line(text, corners, best.confidence()).ok()?;
    Some(Line::new(whole, words))
}

#[expect(
    unsafe_code,
    reason = "the range is made of the units of this text, and a bad one is an error"
)]
fn part(
    text: &VNRecognizedText,
    range: NSRange,
) -> Option<objc2::rc::Retained<VNRectangleObservation>> {
    unsafe { text.boundingBoxForRange_error(range) }.ok()
}

/// Vision counts from the bottom left in shares of the picture.
#[expect(
    unsafe_code,
    reason = "getters of a box that Vision made and that is held here"
)]
fn corners(
    place: &VNRectangleObservation,
    (width, height): (u32, u32),
) -> Result<Corners, ReadingError> {
    let points = unsafe {
        [
            place.topLeft(),
            place.topRight(),
            place.bottomRight(),
            place.bottomLeft(),
        ]
    };
    let pixels = points.map(|point| {
        let x = point.x as f32 * width as f32;
        [x, (1.0 - point.y) as f32 * height as f32]
    });
    Corners::fitted(pixels, width, height)
}

/// The words of `text`, each with where it starts and how long it is in UTF-16
/// units, which is how Vision counts.
fn words(text: &str) -> impl Iterator<Item = (usize, usize, &str)> {
    let mut units = 0;
    let mut seen = 0;
    text.split_whitespace().map(move |word| {
        let start = word.as_ptr().addr() - text.as_ptr().addr();
        units += text[seen..start].encode_utf16().count();
        let at = units;
        let length = word.encode_utf16().count();
        units += length;
        seen = start + word.len();
        (at, length, word)
    })
}
