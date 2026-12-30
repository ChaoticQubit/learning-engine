use std::ops::Range;

use super::baseline::TextLine;
use super::colour::{Colours, of_stroke};
use super::ink::Ink;
use super::numbers::{track as tracking, word as number};
use super::past::past_ends;
use super::quantile::{middle, quantile};
use super::reading::ReadLine;
use super::track::{Track, dark_near_baseline, stroke_below};

/// What shows under one read word.
#[derive(Clone, Copy)]
pub(crate) struct Measure {
    /// Which read line and which word of it.
    pub(crate) place: (usize, usize),
    /// The share of the word with a stroke below it.
    pub(crate) cover: f32,
    /// How deep that stroke runs, in letter heights.
    pub(crate) depth: f32,
    /// The stroke in the gap after the word, if a word follows on the line.
    pub(crate) gap: Option<f32>,
    /// The darkness along the baseline, under the word and in the gap.
    pub(crate) near: f32,
    pub(crate) near_gap: f32,
    /// The width of the word in letter heights.
    pub(crate) wide: f32,
    /// The room to the next line of text in letter heights.
    pub(crate) room: f32,
    /// How far the stroke of the line runs past each end of the text, in
    /// letter heights.
    pub(crate) past: [f32; 2],
    /// Whether the stroke shows from end to end under the words of the line.
    pub(crate) unbroken: bool,
    pub(crate) colours: Colours,
    /// The colour of the stroke under the word.
    pub(crate) stroke: [f32; 2],
}

/// Measures every word of the lines of one frame.
pub(crate) fn measure_all(ink: &Ink, lines: &[TextLine], read: &[ReadLine]) -> Vec<Measure> {
    let white = white(ink, lines);
    let lines_of = |(i, line): (usize, &TextLine)| {
        let under = Under::new(ink, line, to_next_line(lines, i));
        let words = read[line.source].words.iter().enumerate();
        words
            .map(|(word, shown)| under.word(word, Colours::of(ink, &shown.corners, white)))
            .collect::<Vec<_>>()
    };
    lines.iter().enumerate().flat_map(lines_of).collect()
}

/// The usual paper of the page, from the middle of each line.
fn white(ink: &Ink, lines: &[TextLine]) -> f32 {
    let middles = lines.iter().map(|line| {
        let [x, y] = line.point(line.length * 0.5, -number::MIDDLE_OF_LETTERS * line.letter);
        ink.paper[ink.pixel(x, y)][1]
    });
    middle(middles.collect())
}

/// The strokes followed under one line of text.
struct Under<'a> {
    ink: &'a Ink,
    line: &'a TextLine,
    past: [f32; 2],
    stroke: Track,
    near: Track,
    faintest: f32,
    room: f32,
}

impl<'a> Under<'a> {
    fn new(ink: &'a Ink, line: &'a TextLine, room: f32) -> Self {
        let to = tracking::TO
            .min(room - tracking::ABOVE_NEXT_LINE)
            .max(tracking::SHALLOWEST_TO);
        let stroke = stroke_below(ink, line, to);
        Self {
            ink,
            line,
            past: past_ends(ink, line, &stroke),
            stroke,
            near: dark_near_baseline(ink, line),
            faintest: (number::NOISE_GAIN * ink.noise).max(number::FAINTEST_STROKE),
            room,
        }
    }

    /// Whether the stroke runs under the whole line. Not told of a line whose
    /// last word is read to stand before its first.
    fn unbroken(&self) -> bool {
        let (Some(first), Some(last)) = (self.line.words.first(), self.line.words.last()) else {
            return false;
        };
        let span = self.stroke.column(first[0])..self.stroke.column(last[1]);
        let Some(under) = self.stroke.strength.get(span) else {
            return false;
        };
        let strong = under.iter().filter(|&&s| s > self.faintest).count();
        strong as f32 >= number::UNBROKEN * under.len() as f32
    }

    /// The colour of the stroke where it shows under the columns of a word.
    fn stroke_colour(&self, columns: Range<usize>) -> [f32; 2] {
        let strong = columns.filter(|&k| self.stroke.strength[k] > self.faintest);
        let pixels: Vec<usize> = strong
            .map(|k| {
                let u = self.stroke.start + k as f32;
                let [x, y] = self.line.point(u, self.stroke.depth[k]);
                self.ink.pixel(x, y)
            })
            .collect();
        of_stroke(self.ink, &pixels)
    }

    fn word(&self, word: usize, colours: Colours) -> Measure {
        let letter = self.line.letter;
        let [left, right] = self.line.words[word];
        let inset = (number::INSET * letter).min((right - left) * number::INSET);
        let first = self.stroke.column(left + inset);
        let past = self.stroke.column(right - inset).max(first + 1);
        let span = first..past.min(self.stroke.strength.len()).max(first);
        let inner = first..past.min(self.stroke.strength.len()).max(first);
        let under = &self.stroke.strength[span.clone()];
        let strong = under.iter().filter(|&&s| s > self.faintest).count();
        let next = self.line.words.get(word + 1);
        let gap = next.map(|next| self.gap((right + next[0]) * 0.5));
        Measure {
            place: (self.line.source, word),
            cover: strong as f32 / under.len().max(1) as f32,
            depth: middle(self.stroke.depth[span.clone()].to_vec()) / letter,
            gap: gap.map(|g| g.0),
            near: quantile(
                &mut self.near.strength[span].to_vec(),
                number::NEAR_LOW_SHARE,
            ),
            near_gap: gap.map_or(-1.0, |g| g.1),
            wide: (right - left) / letter,
            room: self.room,
            past: self.past,
            unbroken: self.unbroken(),
            colours,
            stroke: self.stroke_colour(inner),
        }
    }

    /// The stroke and the darkness along the baseline in a gap between words.
    fn gap(&self, centre: f32) -> (f32, f32) {
        let around = |track: &Track, reach: usize| {
            let at = track.column(centre);
            let past = (at + reach + 1).min(track.strength.len());
            track.strength[at.saturating_sub(reach)..past].to_vec()
        };
        let stroke = middle(around(&self.stroke, number::GAP_SAMPLES));
        let near = around(&self.near, (number::NEAR_GAP * self.line.letter) as usize);
        (stroke, near.into_iter().fold(1.0, f32::min))
    }
}

/// How far below a line of text the next one starts, in its letter heights.
pub(crate) fn to_next_line(lines: &[TextLine], of: usize) -> f32 {
    let line = &lines[of];
    let others = lines.iter().enumerate().filter(|(k, _)| *k != of);
    others
        .filter_map(|(_, other)| below(line, other))
        .fold(number::NO_NEXT_LINE, f32::min)
}

fn below(line: &TextLine, other: &TextLine) -> Option<f32> {
    let start = line.point(0.0, 0.0);
    let end = line.point(line.length, 0.0);
    let (from, to) = (other.point(0.0, 0.0), other.point(other.length, 0.0));
    let overlap = end[0].min(to[0]) - start[0].max(from[0]);
    let unlike = (other.letter / line.letter - 1.0).abs() > number::UNLIKE_HEIGHT;
    if overlap < number::OVERLAP * line.length.min(other.length) || unlike {
        return None;
    }
    let x = line.point(line.length * 0.5, 0.0)[0].clamp(from[0], to[0].max(from[0]));
    let there = other.point((x - from[0]) / other.along[0], 0.0)[1];
    let here = line.point((x - start[0]) / line.along[0], 0.0)[1];
    let apart = there - here;
    (apart > number::CLOSEST_NEXT_LINE * line.letter).then_some(apart / line.letter)
}
