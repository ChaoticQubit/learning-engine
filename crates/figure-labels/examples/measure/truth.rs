//! What the PDF itself says stands in a figure.

use contract::PageIndex;
use gateway_pdf::{Frame, PdfDocument};

/// The most labels asked for in one figure.
const MOST_ASKED: usize = 60;

#[derive(Clone, Copy)]
pub(crate) enum Grain {
    /// Every word of the PDF is a label.
    Words,
    /// Words beside and below each other are one label.
    Blocks,
}

#[derive(Clone)]
pub(crate) struct Block {
    pub(crate) text: String,
    pub(crate) boxes: Vec<Frame>,
}

pub(crate) struct Wanted {
    pub(crate) labels: Vec<String>,
    /// Every block of the figure, to say where a label truly stands. None for
    /// labels that were named by hand.
    pub(crate) truth: Vec<Block>,
}

pub(crate) fn plain(text: &str) -> String {
    let kept = text.chars().filter(|one| one.is_alphanumeric());
    kept.flat_map(char::to_lowercase).collect()
}

impl Wanted {
    pub(crate) fn of(
        book: &dyn PdfDocument,
        (page, frame): (PageIndex, Frame),
        named: Option<&str>,
        grain: Grain,
    ) -> Self {
        if let Some(named) = named {
            let labels = named.split('|').map(str::to_owned).collect();
            return Self {
                labels,
                truth: Vec::new(),
            };
        }
        let mut truth = words(book, page, frame);
        if matches!(grain, Grain::Blocks) {
            truth = blocks(truth);
        }
        let mut labels: Vec<String> = Vec::new();
        for block in &truth {
            let letters = plain(&block.text);
            let worth = letters.len() > 1 && letters.chars().any(char::is_alphabetic);
            if worth && !labels.iter().any(|held| plain(held) == letters) {
                labels.push(block.text.clone());
            }
        }
        labels.truncate(MOST_ASKED);
        Self { labels, truth }
    }
}

fn words(book: &dyn PdfDocument, page: PageIndex, frame: Frame) -> Vec<Block> {
    let sizes = book.sizes().expect("sizes");
    let size = sizes[page.get() as usize];
    let text = book.words(page).expect("words");
    let placed = text.words().iter().filter_map(|word| {
        let side = |share: f64, of: f32| share as f32 * of;
        let place = Frame::new(
            side(word.place.left(), size.width),
            side(word.place.top(), size.height),
            side(word.place.right(), size.width),
            side(word.place.bottom(), size.height),
        )?;
        let across = f32::midpoint(place.left(), place.right());
        let down = f32::midpoint(place.top(), place.bottom());
        let inside = (frame.left()..frame.right()).contains(&across)
            && (frame.top()..frame.bottom()).contains(&down);
        let said = text.word_text(word).expect("a word");
        let read = said.trim_end_matches(['.', ' ']);
        let lettered = inside && !plain(read).is_empty();
        lettered.then(|| Block {
            text: read.to_owned(),
            boxes: vec![cut(place, read.chars().count(), said.chars().count())],
        })
    });
    placed.collect()
}

/// Joins a word to the block whose last word it follows in a row, or whose
/// rows it stands right below.
fn blocks(words: Vec<Block>) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    for word in words {
        let place = word.boxes[0];
        let tall = place.bottom() - place.top();
        let follows = |block: &&mut Block| {
            let last = block.boxes[block.boxes.len() - 1];
            let level = (last.top() - place.top()).abs() < tall / 2.0;
            let gap = place.left() - last.right();
            let beside = level && (-tall..tall * 0.8).contains(&gap);
            let under = (place.top() - last.bottom()).abs() < tall * 0.5;
            let across = |held: &Frame| held.left() < place.right() && place.left() < held.right();
            beside || (under && block.boxes.iter().any(across))
        };
        match blocks.iter_mut().rev().find(follows) {
            Some(block) => {
                block.text = format!("{} {}", block.text, word.text);
                block.boxes.extend(word.boxes);
            }
            None => blocks.push(word),
        }
    }
    blocks
}

/// The box of the first `kept` of `all` letters, to leave out dot leaders.
fn cut(place: Frame, kept: usize, all: usize) -> Frame {
    let wide = (place.right() - place.left()) * kept as f32 / all as f32;
    let right = place.left() + wide;
    Frame::new(place.left(), place.top(), right, place.bottom()).unwrap_or(place)
}
