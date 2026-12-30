use std::collections::{BTreeMap, BTreeSet};

use gateway_ocr::Reading;
use gateway_pdf::Frame;

use crate::area::Area;
use crate::chains::{Chain, WORD_GAP, chains};
use crate::letters::{LONG_ENOUGH, Sought, letters, one_slip};
use crate::picture::Sides;
use crate::seen::{Seen, seen};
use crate::{Drawn, LONGEST_LABEL, MOST_LABELS, Refusal, TooMuch};

/// The highest space between a label and a row that is a part of it, and the
/// room of a cover around its words, as shares of the height of the letters.
const TIGHT_ROW: f32 = 0.5;
const ROOM: f32 = 0.25;
const LEAST_ROOM: f32 = 2.0;

/// The fewest letters of a label that is placed: a recogniser too often misses
/// a second copy of a shorter one.
const LEAST_LETTERS: usize = 3;

/// A figure with this many slanted words has text that is read badly, where a
/// second copy of a label may stand unread.
const MOST_SLANTED: usize = 3;

/// The room in points that a caller may add around a cover.
const SPARE: f32 = 2.0;

/// For each of `labels` the frame that covers it, in points of the page. Offer
/// only placed labels: covers may touch, and none reaches into the words of
/// another placed one, also when grown by 2 points.
pub fn places(
    reading: &Reading,
    drawn: Drawn,
    labels: &[&str],
) -> Result<Vec<Result<Frame, Refusal>>, TooMuch> {
    if labels.len() > MOST_LABELS {
        return Err(TooMuch);
    }
    let sides = Sides::of(drawn);
    let words = seen(reading, sides)?;
    if words.iter().filter(|word| word.slanted).count() >= MOST_SLANTED {
        return Ok(vec![Err(Refusal::TooUnsure); labels.len()]);
    }
    let wanted: Vec<String> = labels.iter().map(|label| letters(label)).collect();
    let runs = chains(&words, &Sought::new(&wanted, true))?;
    let page = Page::new(&words, &runs, &wanted);
    let found: Vec<_> = wanted.iter().map(|one| page.find(one)).collect();
    Ok(apart(&found, sides))
}

struct Page<'a> {
    words: &'a [Seen],
    by_letters: BTreeMap<&'a str, Vec<&'a Chain>>,
    by_length: BTreeMap<usize, Vec<&'a Chain>>,
    wanted: BTreeMap<&'a str, usize>,
}

impl<'a> Page<'a> {
    fn new(words: &'a [Seen], runs: &'a [Chain], wanted: &'a [String]) -> Self {
        let mut by_letters: BTreeMap<&str, Vec<&Chain>> = BTreeMap::new();
        let mut by_length: BTreeMap<usize, Vec<&Chain>> = BTreeMap::new();
        for run in runs {
            by_letters.entry(&run.letters).or_default().push(run);
            let length = run.letters.chars().count();
            by_length.entry(length).or_default().push(run);
        }
        let mut asked = BTreeMap::new();
        for one in wanted {
            *asked.entry(one.as_str()).or_insert(0) += 1;
        }
        Self {
            words,
            by_letters,
            by_length,
            wanted: asked,
        }
    }

    /// The one run that is this label, if nothing speaks against it.
    fn find(&self, label: &str) -> Result<&'a Chain, Refusal> {
        if label.is_empty() || label.chars().count() > LONGEST_LABEL {
            return Err(Refusal::NotFound);
        }
        let hits = self.hits(label);
        let within = self.within_a_word(label);
        let [hit] = hits[..] else {
            return Err(self.why_not(label, hits.len(), within));
        };
        if self.wanted.get(label) > Some(&1) {
            Err(Refusal::SameAsAnother)
        } else if within || self.joined(hit) {
            Err(Refusal::PartOfLonger)
        } else if label.chars().count() < LEAST_LETTERS
            || self.unsure(hit)
            || self.nearly_again(label, Some(hit))
            || self.mostly_again(label, hit)
        {
            Err(Refusal::TooUnsure)
        } else {
            Ok(hit)
        }
    }

    /// The runs that read as the label. One that only takes some of the words
    /// of another into a further row is the same place, read worse.
    fn hits(&self, label: &str) -> Vec<&'a Chain> {
        let all = self.by_letters.get(label).map_or(&[][..], Vec::as_slice);
        let worse = |run: &Chain| {
            let better = |other: &&&Chain| {
                other.rows.len() < run.rows.len() && run.words.iter().any(|&at| other.holds(at))
            };
            all.iter().any(|other| better(&other))
        };
        all.iter().copied().filter(|run| !worse(run)).collect()
    }

    fn why_not(&self, label: &str, hits: usize, within: bool) -> Refusal {
        if hits > 1 {
            Refusal::MoreThanOnce
        } else if within {
            Refusal::PartOfLonger
        } else if self.nearly_again(label, None) {
            Refusal::TooUnsure
        } else {
            Refusal::NotFound
        }
    }

    fn unsure(&self, run: &Chain) -> bool {
        run.words.iter().any(|&at| self.words[at].unsure)
    }

    /// A short label stands inside many words that have nothing to do with it,
    /// so it is looked for only in lines that were not read word by word.
    fn within_a_word(&self, label: &str) -> bool {
        let long = label.chars().count() >= LONG_ENOUGH;
        self.words.iter().any(|word| {
            (long || word.unsure) && word.letters != label && word.letters.contains(label)
        })
    }

    /// Whether another word stands so close that the run is a part of more.
    fn joined(&self, run: &Chain) -> bool {
        let (across, down) = (run.tall * WORD_GAP, run.tall * TIGHT_ROW);
        let others = self.words.iter().enumerate();
        others
            .filter(|(at, word)| !word.letters.is_empty() && !run.holds(*at))
            .any(|(_, word)| {
                let near = |row: &Area| row.grown(across, down).overlaps(word.area);
                run.rows.iter().any(near)
            })
    }

    /// Whether other words read one letter off the label, which may be a second
    /// copy of it that was read badly. Another label that is asked for is not.
    fn nearly_again(&self, label: &str, hit: Option<&Chain>) -> bool {
        let length = label.chars().count();
        if length < LONG_ENOUGH {
            return false;
        }
        let taken = self.taken(label, hit);
        let close = self.by_length.range(length - 1..=length + 1);
        close.flat_map(|(_, runs)| runs).any(|run| {
            one_slip(label, &run.letters) && !run.words.iter().any(|at| taken.contains(at))
        })
    }

    /// Whether the other words of some line hold three quarters of the label in
    /// a row: a second copy that was read with several slips.
    fn mostly_again(&self, label: &str, hit: &Chain) -> bool {
        let letters: Vec<char> = label.chars().collect();
        if letters.len() < LONG_ENOUGH {
            return false;
        }
        let taken = self.taken(label, Some(hit));
        let mut lines: BTreeMap<usize, String> = BTreeMap::new();
        for (at, word) in self.words.iter().enumerate() {
            if !taken.contains(&at) {
                lines.entry(word.line).or_default().push_str(&word.letters);
            }
        }
        let pieces = letters.windows((letters.len() * 3).div_ceil(4));
        let pieces: Vec<String> = pieces.map(|piece| piece.iter().collect()).collect();
        let holds = |line: &String| pieces.iter().any(|piece| line.contains(piece.as_str()));
        lines.values().any(holds)
    }

    /// The words of the label's own run and of the other labels asked for.
    fn taken(&self, label: &str, hit: Option<&Chain>) -> BTreeSet<usize> {
        let mut taken = self.of_others(label);
        taken.extend(hit.iter().flat_map(|hit| hit.words.iter()));
        taken
    }

    /// The words that are another label that is asked for.
    fn of_others(&self, label: &str) -> BTreeSet<usize> {
        let others = self.wanted.keys().filter(|&&other| other != label);
        let runs = others.filter_map(|other| self.by_letters.get(other));
        let words = runs.flatten().flat_map(|run| run.words.iter());
        words.copied().collect()
    }
}

fn cover(run: &Chain, sides: Sides) -> Option<Frame> {
    let room = (run.tall * ROOM).max(LEAST_ROOM);
    sides.on_page(run.around().grown(room, room))
}

/// Refuses both of two labels when the cover of one reaches into the other.
fn apart(found: &[Result<&Chain, Refusal>], sides: Sides) -> Vec<Result<Frame, Refusal>> {
    let spare = sides.pixels(SPARE);
    let covers: Vec<Result<(Frame, &Chain), Refusal>> = found
        .iter()
        .map(|one| {
            let run = (*one)?;
            let place = cover(run, sides).ok_or(Refusal::TooUnsure)?;
            Ok((place, run))
        })
        .collect();
    let mut crowded = vec![false; covers.len()];
    for (at, one) in covers.iter().enumerate() {
        let Ok((place, _)) = one else { continue };
        let reach = sides.in_picture(*place).grown(spare, spare);
        for (other, two) in covers.iter().enumerate() {
            let into = |run: &Chain| run.rows.iter().any(|&row| reach.overlaps(row));
            if other != at && two.as_ref().is_ok_and(|(_, run)| into(run)) {
                (crowded[at], crowded[other]) = (true, true);
            }
        }
    }
    let judged = covers.into_iter().zip(crowded);
    judged
        .map(|(one, crowded)| match one {
            Ok(_) if crowded => Err(Refusal::Crowded),
            one => one.map(|(place, _)| place),
        })
        .collect()
}
