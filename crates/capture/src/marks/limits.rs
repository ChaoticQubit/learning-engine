use contract::Picture;

use super::numbers::limit;
use super::reading::{Corners, Frame, PageWords};
use crate::CaptureError;

pub(crate) fn check(frames: &[Frame<'_>], page: &PageWords<'_>) -> Result<(), CaptureError> {
    if frames.len() > limit::FRAMES {
        return Err(CaptureError::TooManyFrames {
            frames: frames.len(),
        });
    }
    if page.count as usize > limit::PAGE_WORDS {
        let words = page.count as usize;
        return Err(CaptureError::TooManyWords { words });
    }
    frames.iter().try_for_each(check_frame)?;
    let read = frames.iter().flat_map(|frame| frame.lines);
    let mut named = read
        .flat_map(|line| &line.words)
        .filter_map(|word| word.page_words)
        .map(|span| span.words().end - 1)
        .chain(page.furniture.iter().copied());
    match named.find(|&word| word >= page.count) {
        Some(word) => Err(CaptureError::PageWord { word }),
        None => Ok(()),
    }
}

pub(crate) fn check_frame(frame: &Frame<'_>) -> Result<(), CaptureError> {
    check_picture(frame.picture)?;
    let lines = frame.lines.len();
    if lines > limit::LINES {
        return Err(CaptureError::TooManyLines { lines });
    }
    let words: usize = frame.lines.iter().map(|line| line.words.len()).sum();
    if words > limit::WORDS {
        return Err(CaptureError::TooManyWords { words });
    }
    let mut corners = frame.lines.iter().flat_map(|line| {
        let words = line.words.iter().map(|word| &word.corners);
        std::iter::once(&line.corners).chain(words)
    });
    let [width, height] = [frame.picture.width(), frame.picture.height()].map(|s| s as f32);
    let slack = limit::OUTSIDE * width.max(height);
    let within = |corners: &Corners| {
        corners.iter().all(|[x, y]| {
            (-slack..=width + slack).contains(x) && (-slack..=height + slack).contains(y)
        })
    };
    corners
        .all(within)
        .then_some(())
        .ok_or(CaptureError::Corner)
}

fn check_picture(picture: &Picture) -> Result<(), CaptureError> {
    let (width, height) = (picture.width(), picture.height());
    let pixels = u64::from(width) * u64::from(height);
    if width.min(height) < limit::SHORTEST_SIDE || pixels > limit::PIXELS {
        return Err(CaptureError::PictureSize { width, height });
    }
    Ok(())
}
