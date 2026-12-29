use contract::Picture;

use super::flat_map::FlatMap;
use super::ink::Ink;
use super::limits::check_frame;
use super::numbers::{flat as number, limit, paper};
use super::quantile::middle;
use super::reading::{Frame, ReadLine, letter_of};
use super::slope::Window;
use super::slope_field::SlopeField;
use crate::CaptureError;

/// A picture with its lines of text made level.
#[derive(Clone, Debug)]
pub struct Flattened {
    pub picture: Picture,
    pub map: FlatMap,
}

/// Makes the lines of text level. `fine` is for a picture that was made level
/// once and then read again. Lines that hold no word of the page are left out
/// of the measure, unless none holds one.
pub fn flatten(frame: &Frame<'_>, fine: bool) -> Result<Flattened, CaptureError> {
    check_frame(frame)?;
    let picture = frame.picture;
    let lines = measured(frame.lines, picture.height() as f32 * limit::BOX_OF_HEIGHT);
    let boxes = middle(lines.iter().map(|line| box_height(line)).collect());
    if boxes < number::SMALLEST_BOX {
        return Ok(Flattened {
            picture: picture.clone(),
            map: FlatMap::level(),
        });
    }
    let ink = Ink::new(picture, letter_of(frame.lines) * paper::LETTER_OF_BOX);
    let window = Window {
        ink: &ink,
        boxes,
        shrink: if fine { number::FINE_SHRINK } else { 1.0 },
    };
    let slopes: Vec<_> = lines.iter().flat_map(|line| window.along(line)).collect();
    let field = SlopeField::new(&window, &slopes);
    let starts = lines
        .iter()
        .map(|l| (l.corners[0][0] + l.corners[1][0]) * 0.5);
    let map = FlatMap::new(&field, &ink, middle(starts.collect()));
    Ok(Flattened {
        picture: map.render(picture)?,
        map,
    })
}

fn measured(lines: &[ReadLine], tallest: f32) -> Vec<&ReadLine> {
    let read = lines
        .iter()
        .filter(|line| !line.words.is_empty() && box_height(line) <= tallest);
    let of_page: Vec<&ReadLine> = read
        .clone()
        .filter(|line| line.words.iter().any(|word| word.page_words.is_some()))
        .collect();
    if of_page.is_empty() {
        read.collect()
    } else {
        of_page
    }
}

fn box_height(line: &ReadLine) -> f32 {
    let heights = line.words.iter().map(|w| w.corners[3][1] - w.corners[0][1]);
    middle(heights.map(f32::abs).collect())
}
