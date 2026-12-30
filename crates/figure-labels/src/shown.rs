//! The check after drawing: what a reading of the covered picture still shows.

use gateway_ocr::Reading;
use gateway_pdf::Frame;

use crate::chains::chains;
use crate::letters::{Sought, letters};
use crate::picture::Sides;
use crate::seen::{Seen, seen};
use crate::{Drawn, LONGEST_LABEL, MOST_LABELS, TooMuch};

/// The fewest letters in a row that count as a piece of a label.
const PIECE: usize = 3;

/// For each covered label, with the frame that covered it, whether `second`, a
/// reading of the covered picture, still shows it or half of its letters. After
/// [`TooMuch`] nothing is known, and every cover counts as showing. Check a
/// drawing of another width too: a recogniser misses at one width what it reads
/// at another.
pub fn still_read(
    second: &Reading,
    drawn: Drawn,
    covered: &[(&str, Frame)],
) -> Result<Vec<bool>, TooMuch> {
    if covered.len() > MOST_LABELS {
        return Err(TooMuch);
    }
    let sides = Sides::of(drawn);
    let words = seen(second, sides)?;
    let wanted: Vec<String> = covered.iter().map(|&(label, _)| letters(label)).collect();
    let runs = chains(&words, &Sought::new(&wanted, false))?;
    let whole: Vec<&str> = runs.iter().map(|run| run.letters.as_str()).collect();
    let lines: Vec<String> = second
        .lines()
        .iter()
        .map(|line| letters(line.whole().text()))
        .collect();
    let shown = wanted.iter().zip(covered).map(|(label, &(_, place))| {
        let long = label.chars().count() >= PIECE;
        label.chars().count() > LONGEST_LABEL
            || whole.contains(&label.as_str())
            || (long && lines.iter().any(|line| line.contains(label)))
            || beside(label, &words, sides, place)
    });
    Ok(shown.collect())
}

/// Whether the words in and around the cover hold half the letters.
fn beside(label: &str, words: &[Seen], sides: Sides, place: Frame) -> bool {
    let cover = sides.in_picture(place);
    let reach = (cover.right - cover.left).min(cover.bottom - cover.top);
    let near = cover.grown(reach, reach);
    let close = words.iter().filter(|word| near.overlaps(word.area));
    let close: Vec<&str> = close.map(|word| word.letters.as_str()).collect();
    let joined = close.concat();
    let label: Vec<char> = label.chars().collect();
    if label.len() < PIECE {
        return joined == label.iter().collect::<String>();
    }
    let mut read = vec![false; label.len()];
    for (at, piece) in label.windows(PIECE).enumerate() {
        let piece: String = piece.iter().collect();
        if joined.contains(&piece) || close.iter().any(|word| word.contains(&piece)) {
            read[at..at + PIECE].fill(true);
        }
    }
    let count = read.into_iter().filter(|&one| one).count();
    !label.is_empty() && count * 2 >= label.len()
}
