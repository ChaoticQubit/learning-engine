use std::collections::HashMap;

use super::measure::Measure;
use super::numbers::evidence as number;
use super::quantile::median;
use super::reading::ReadLine;

/// What one frame says about one word of the page.
#[derive(Clone, Copy)]
pub(crate) struct Said {
    pub(crate) word: u32,
    /// For or against a mark under the word.
    pub(crate) under: f32,
    /// For or against a mark that goes on to the next word of the page.
    pub(crate) onward: Option<f32>,
}

/// What the words of a frame are held against.
struct Page<'a> {
    by_place: HashMap<(usize, usize), &'a Measure>,
    /// The usual darkness along the baseline, and where that starts to count.
    usual: f32,
    even: f32,
}

pub(crate) fn underline_evidence(lines: &[ReadLine], measures: &[Measure]) -> Vec<Said> {
    let usual = median(measures.iter().map(|m| m.near).collect()).unwrap_or(0.0);
    let [base, gain] = number::NEAR_FROM_USUAL;
    let [low, high] = number::NEAR_EVEN;
    let page = Page {
        by_place: measures.iter().map(|m| (m.place, m)).collect(),
        usual,
        even: (base + gain * usual).clamp(low, high),
    };
    let word_of = |line: usize, word: usize| {
        let read = lines.get(line).and_then(|l| l.words.get(word));
        read.and_then(|w| w.page_word)
    };
    let said = measures.iter().filter_map(|m| {
        let (line, at) = m.place;
        let word = word_of(line, at)?;
        let onward = match word_of(line, at + 1) {
            Some(next) if next == word + 1 => page.gap(m),
            Some(_) => None,
            None => Some(0.0),
        };
        Some(Said {
            word,
            under: page.word(m),
            onward,
        })
    });
    said.collect()
}

impl Page<'_> {
    fn word(&self, m: &Measure) -> f32 {
        let mut far = (m.cover - number::COVER_EVEN) * number::COVER_GAIN;
        let above = m.near - self.even;
        let gain = if m.near > self.even {
            number::NEAR_GAIN
        } else {
            number::NEAR_AGAINST / (self.even - self.usual).max(number::NARROWEST_SPREAD)
        };
        let weight = (m.wide / number::FULL_WIDTH).clamp(number::LEAST_WEIGHT, 1.0);
        if far > 0.0 && self.deep(m) && !self.tied(m) {
            far *= number::DEEP_WEIGHT;
        }
        let limit = number::WORD_LIMIT;
        far.max(above * gain).clamp(-limit, limit) * weight
    }

    fn deep(&self, m: &Measure) -> bool {
        m.depth > number::DEEP.min(m.room - number::ABOVE_NEXT_LINE)
    }

    /// Whether a stroke goes on to the word after this one or came from the
    /// one before.
    fn tied(&self, m: &Measure) -> bool {
        let (line, word) = m.place;
        let goes_on = m.gap.is_none_or(|gap| gap > number::TIED_GAP);
        let before = word
            .checked_sub(1)
            .and_then(|w| self.by_place.get(&(line, w)));
        let came = before.is_none_or(|b| b.gap.is_some_and(|gap| gap > number::TIED_GAP));
        goes_on && came
    }

    fn gap(&self, m: &Measure) -> Option<f32> {
        let gap = m.gap?;
        let (line, word) = m.place;
        let next = self.by_place.get(&(line, word + 1));
        let both_deep = self.deep(m) && next.is_none_or(|n| self.deep_of(n, m));
        let even = if both_deep {
            number::DEEP_GAP_EVEN
        } else {
            number::GAP_EVEN
        };
        let far = (gap - even) * number::GAP_GAIN;
        let near = (m.near_gap - number::NEAR_GAP_EVEN) * number::NEAR_GAP_GAIN;
        let [low, high] = number::GAP_LIMITS;
        Some(far.max(near).clamp(low, high))
    }

    fn deep_of(&self, next: &Measure, here: &Measure) -> bool {
        next.depth > number::DEEP.min(here.room - number::ABOVE_NEXT_LINE)
    }
}
