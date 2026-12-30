use figure_labels::{Drawn, Place, Refusal, places};
use gateway_ocr::{Corners, Line, Reading, Span};
use gateway_pdf::Frame;

/// A letter is so wide, and a line so high, in pixels.
pub(crate) const LETTER: f32 = 10.0;
pub(crate) const HIGH: f32 = 20.0;

pub(crate) fn frame([left, top, right, bottom]: [f32; 4]) -> Frame {
    Frame::new(left, top, right, bottom).expect("a frame")
}

/// Points 100 to 700 across and 200 to 600 down.
pub(crate) fn drawn() -> Drawn {
    Drawn {
        frame: frame([100.0, 200.0, 700.0, 600.0]),
        width: 1_200,
    }
}

pub(crate) fn corners(left: f32, top: f32, wide: f32, high: f32) -> Corners {
    let (right, bottom) = (left + wide, top + high);
    let points = [[left, top], [right, top], [right, bottom], [left, bottom]];
    Corners::fitted(points, 1_200, 800).expect("in the picture")
}

pub(crate) fn word(text: &str, corners: Corners, confidence: f32) -> Span {
    Span::word(text.to_owned(), corners, confidence).expect("a word")
}

/// A line of `text` from `left` and `top`, one letter wide for each space.
pub(crate) fn sure_line(text: &str, (left, top): (f32, f32), confidence: f32) -> Line {
    let mut at = left;
    let mut words = Vec::new();
    for part in text.split(' ') {
        let wide = part.chars().count() as f32 * LETTER;
        words.push(word(part, corners(at, top, wide, HIGH), confidence));
        at += wide + LETTER;
    }
    let all = corners(left, top, at - LETTER - left, HIGH);
    let whole = Span::line(text.to_owned(), all, confidence).expect("a line");
    Line::new(whole, words)
}

pub(crate) fn line(text: &str, place: (f32, f32)) -> Line {
    sure_line(text, place, 1.0)
}

pub(crate) fn reading(lines: Vec<Line>) -> Reading {
    Reading::new(lines).expect("a reading")
}

pub(crate) fn placed(lines: Vec<Line>, labels: &[&str]) -> Vec<Result<Place, Refusal>> {
    places(&reading(lines), drawn(), labels).expect("within bounds")
}

pub(crate) fn found(lines: Vec<Line>, labels: &[&str]) -> Vec<Result<Frame, Refusal>> {
    let places = placed(lines, labels).into_iter();
    places
        .map(|place| place.map(|place| place.cover()))
        .collect()
}

/// Whether the frame holds the pixels from `left` and `top` to `right` and
/// `bottom`.
pub(crate) fn holds(place: Frame, [left, top, right, bottom]: [f32; 4]) -> bool {
    place.left() <= 100.0 + left / 2.0
        && place.top() <= 200.0 + top / 2.0
        && place.right() >= 100.0 + right / 2.0
        && place.bottom() >= 200.0 + bottom / 2.0
}

/// A line that is one word.
pub(crate) fn alone(text: &str, place: Corners, confidence: f32) -> Line {
    let whole = Span::line(text.to_owned(), place, confidence).expect("a line");
    Line::new(whole, vec![word(text, place, confidence)])
}
