//! Holds each place against what the PDF says.

use std::collections::BTreeMap;

use contract::Picture;
use figure_labels::{Drawn, Refusal};
use gateway_pdf::Frame;

use crate::truth::{Block, Wanted, plain};

/// A pixel darker than this is ink.
const DARK: u32 = 3 * 128;

#[derive(Default)]
pub(crate) struct Tally {
    figures: usize,
    asked: usize,
    placed: usize,
    wrong: usize,
    elsewhere: usize,
    inked: usize,
    pub(crate) shown: usize,
    pub(crate) only_wider: usize,
    pub(crate) still: usize,
    pub(crate) undrawn: usize,
    pub(crate) too_much: usize,
    why: BTreeMap<String, usize>,
    seconds: Vec<f64>,
}

impl Tally {
    pub(crate) fn refused(&mut self, labels: &[&str], found: &[Result<Frame, Refusal>], tag: &str) {
        for (label, why) in labels
            .iter()
            .zip(found)
            .filter_map(|(l, one)| Some((l, one.err()?)))
        {
            println!("REFUSED {tag}: {why:?} {label}");
            *self.why.entry(format!("{why:?}")).or_default() += 1;
        }
    }

    pub(crate) fn figure(&mut self, asked: usize, seconds: f64, tag: &str) {
        self.figures += 1;
        self.asked += asked;
        self.seconds.push(seconds);
        println!("TIME {tag} {seconds:.2}");
    }

    pub(crate) fn judge(
        &mut self,
        wanted: &Wanted,
        covered: &[(&str, Frame)],
        (first, drawn): (&Picture, Drawn),
        tag: &str,
    ) {
        self.placed += covered.len();
        if wanted.truth.is_empty() {
            for (label, place) in covered {
                println!("BYEYE {tag}: {label} {place:?}");
            }
            return;
        }
        for &(label, place) in covered {
            let same = |block: &&Block| plain(&block.text) == plain(label);
            let Some(true_one) = wanted
                .truth
                .iter()
                .filter(same)
                .find(|one| holds(place, one))
            else {
                println!("WRONG {tag}: {label} {place:?}");
                self.wrong += 1;
                continue;
            };
            let again = |block: &Block| {
                !holds(place, block)
                    && format!(" {} ", block.text.to_lowercase())
                        .contains(&format!(" {} ", label.to_lowercase()))
            };
            if wanted.truth.iter().any(again) {
                println!("ELSEWHERE {tag}: {label}");
                self.elsewhere += 1;
            }
            let ink: usize = true_one
                .boxes
                .iter()
                .map(|&one| left_over(first, drawn, one, place))
                .sum();
            if ink > 6 {
                println!("INK {tag}: {label} {ink}");
                self.inked += 1;
            }
        }
    }
}

/// Whether the middle of every word of the block lies in the cover, and the
/// cover reaches across it to within a point.
fn holds(place: Frame, block: &Block) -> bool {
    block.boxes.iter().all(|one| {
        let down = f32::midpoint(one.top(), one.bottom());
        (place.top()..place.bottom()).contains(&down)
            && place.left() <= one.left() + 1.0
            && place.right() >= one.right() - 1.0
    })
}

/// The dark pixels of the word, without the top and bottom fifth of its box,
/// that the cover leaves.
fn left_over(picture: &Picture, drawn: Drawn, word: Frame, place: Frame) -> usize {
    let scale = drawn.width as f32 / (drawn.frame.right() - drawn.frame.left());
    let edge = (word.bottom() - word.top()) / 5.0;
    let across = |x: f32| ((x - drawn.frame.left()) * scale).max(0.0) as u32;
    let down = |y: f32| ((y - drawn.frame.top()) * scale).max(0.0) as u32;
    let rows = down(word.top() + edge)..down(word.bottom() - edge).min(picture.height());
    let columns = across(word.left())..across(word.right()).min(picture.width());
    let covered = |x: u32, y: u32| {
        (across(place.left())..=across(place.right())).contains(&x)
            && (down(place.top())..=down(place.bottom())).contains(&y)
    };
    let pixels = rows.flat_map(|y| columns.clone().map(move |x| (x, y)));
    pixels
        .filter(|&(x, y)| !covered(x, y))
        .filter(|&(x, y)| {
            let at = (y * picture.width() + x) as usize * 4;
            let colour = &picture.pixels()[at..at + 3];
            colour.iter().map(|&one| u32::from(one)).sum::<u32>() < DARK
        })
        .count()
}

pub(crate) fn report(tallies: &BTreeMap<(String, u32), Tally>) {
    println!(
        "book width figures asked placed wrong elsewhere ink dropped wider still why best worst"
    );
    for ((book, width), tally) in tallies {
        let mut seconds = tally.seconds.clone();
        seconds.sort_by(f64::total_cmp);
        let Tally {
            figures,
            asked,
            placed,
            wrong,
            elsewhere,
            inked,
            shown,
            only_wider,
            still,
            ..
        } = tally;
        println!(
            "SUM {book} {width} {figures} {asked} {placed} {wrong} {elsewhere} {inked} {shown} {only_wider} {still} {:?} {:.2} {:.2} undrawn={} toomuch={}",
            tally.why,
            seconds.first().unwrap_or(&0.0),
            seconds.last().unwrap_or(&0.0),
            tally.undrawn,
            tally.too_much,
        );
    }
}
