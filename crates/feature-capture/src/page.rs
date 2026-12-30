use capture::{Frame, PageWords, Sighting, choose_frames, find_marks, flatten};
use contract::{CaptureId, PageIndex, Picture};
use gateway_ocr::TextReader;
use gateway_store::PageReading;
use gateway_video::Video;

use crate::book::Book;
use crate::halt::Halt;
use crate::marks::new_marks;
use crate::progress::Moment;
use crate::read::{Text, read};

/// With fewer good frames of a page than this, what was found is less sure.
const ENOUGH_FRAMES: usize = 2;

type Source<'a> = (&'a dyn Video, &'a dyn TextReader, &'a Book);

struct Level {
    picture: Picture,
    text: Text,
}

/// The marks of one page from the best of the moments that show it.
pub(crate) fn read_page(
    source: Source<'_>,
    video: CaptureId,
    page: PageIndex,
    moments: &[Moment],
) -> Result<PageReading, Halt> {
    let (_, _, book) = source;
    let sightings: Vec<Sighting> = moments
        .iter()
        .map(|moment| Sighting {
            at: moment.at,
            matched: moment.seen.map_or(0, |seen| seen.matched),
            sharpness: f64::from(moment.sharpness),
        })
        .collect();
    let (level, good) = level_frames(source, page, &sightings)?;
    let (Some(count), Some(text)) = (
        book.index.word_count(page),
        book.texts.get(page.get() as usize),
    ) else {
        return Ok(PageReading::NotReadable);
    };
    let furniture = book.running.words_of(text);
    let words = PageWords {
        count,
        furniture: &furniture,
    };
    let frames: Vec<Frame<'_>> = level
        .iter()
        .map(|level| Frame {
            picture: &level.picture,
            lines: &level.text.lines,
        })
        .collect();
    let Ok(found) = find_marks(&frames, &words) else {
        return Ok(PageReading::NotReadable);
    };
    let few_frames = good < ENOUGH_FRAMES;
    Ok(PageReading::Read {
        page,
        marks: new_marks((video, page), book, &found, few_frames),
        few_frames,
    })
}

/// The frames of the best moments of a page, and how many of them are good.
fn level_frames(
    source: Source<'_>,
    page: PageIndex,
    sightings: &[Sighting],
) -> Result<(Vec<Level>, usize), Halt> {
    let choice = choose_frames(sightings);
    let mut level = Vec::new();
    let mut good = 0;
    for (rank, &chosen) in choice.frames.iter().enumerate() {
        if let Some(frame) = level_frame(source, page, sightings[chosen].at)? {
            good += usize::from(rank < choice.good);
            level.push(frame);
        }
    }
    Ok((level, good))
}

/// The still at `at` with its lines made level, coarse and then fine, and read
/// again after each. Nothing when a reading shows no word of the page.
fn level_frame(
    (video, reader, book): Source<'_>,
    page: PageIndex,
    at: std::time::Duration,
) -> Result<Option<Level>, Halt> {
    let picture = video.still(at).map_err(Halt::failed)?;
    let text = read(reader, &picture)?;
    let mut level = Level { picture, text };
    let found = level.text.found(book);
    level.text.number(&found, page.get());
    for fine in [false, true] {
        let frame = Frame {
            picture: &level.picture,
            lines: &level.text.lines,
        };
        let Ok(flat) = flatten(&frame, fine) else {
            return Ok(None);
        };
        level.picture = flat.picture;
        level.text = read(reader, &level.picture)?;
        let found = level.text.found(book);
        if level.text.number(&found, page.get()) == 0 {
            return Ok(None);
        }
    }
    Ok(Some(level))
}
