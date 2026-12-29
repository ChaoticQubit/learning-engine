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
    /// Whether the read word it comes from stands for other words as well.
    pub(crate) shared: bool,
    /// Whether that read word goes on to the word after this one.
    pub(crate) joined: bool,
}

/// What the words of a frame are held against.
struct Page<'a> {
    by_place: HashMap<(usize, usize), &'a Measure>,
    /// The usual darkness along the baseline, and where that starts to count.
    usual: f32,
    even: f32,
    /// The usual colour of print, red against blue.
    print: f32,
}

pub(crate) fn underline_evidence(lines: &[ReadLine], measures: &[Measure]) -> Vec<Said> {
    let usual = median(measures.iter().map(|m| m.near).collect()).unwrap_or(0.0);
    let [base, gain] = number::NEAR_FROM_USUAL;
    let [low, high] = number::NEAR_EVEN;
    let page = Page {
        by_place: measures.iter().map(|m| (m.place, m)).collect(),
        usual,
        even: (base + gain * usual).clamp(low, high),
        print: median(measures.iter().map(|m| m.colours.print[0]).collect()).unwrap_or(0.0),
    };
    let span_of = |line: usize, word: usize| {
        let read = lines.get(line).and_then(|l| l.words.get(word));
        read.and_then(|w| w.page_words)
    };
    let said = measures.iter().flat_map(|m| {
        let (line, at) = m.place;
        let span = span_of(line, at)?.words();
        let onward = match span_of(line, at + 1) {
            Some(next) if next.words().start == span.end => page.gap(m),
            Some(_) => None,
            None => Some(0.0),
        };
        let onward = match page.print_alone(m) {
            true => onward.map(|g| g.min(number::NO_MARK)),
            false => onward,
        };
        let under = page.word(m);
        let last = span.end - 1;
        let shared = span.len() > 1;
        Some(span.map(move |word| Said {
            word,
            under,
            onward: onward.filter(|_| word == last),
            shared,
            joined: word < last,
        }))
    });
    said.flatten().collect()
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
        let said = if self.no_mark(m) {
            far.min(above * gain).min(number::NO_MARK)
        } else {
            far.max(above * gain)
        };
        said.clamp(-limit, limit) * weight
    }

    /// Whether the word may carry no mark of its own: a rule, a link or print
    /// in white on black.
    fn no_mark(&self, m: &Measure) -> bool {
        let rule = m.past[0].max(m.past[1]) >= number::RULE;
        rule || self.link(m) || m.colours.paper < number::DARK_PAPER
    }

    /// Whether not even the gap after the word may carry one: a rule past
    /// both ends of the text, or a link on both sides of it.
    fn print_alone(&self, m: &Measure) -> bool {
        let rule = m.past[0].min(m.past[1]) >= number::RULE && m.unbroken;
        let (line, word) = m.place;
        let next = self.by_place.get(&(line, word + 1));
        rule || (self.link(m) && next.is_some_and(|next| self.link(next)))
    }

    /// A coloured word with a line of its own colour, as a link has.
    fn link(&self, m: &Measure) -> bool {
        let coloured = m.colours.print[0] - self.print;
        coloured.abs() > number::COLOURED && m.stroke[0] * coloured > number::SAME_COLOUR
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
