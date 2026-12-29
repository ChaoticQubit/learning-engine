use hayro::kurbo::{Point, Rect, Vec2};

use crate::letters::Letter;

/// Steps in font sizes that end a word or a line.
const WORD_GAP: f64 = 0.15;
const STEP_BACK: f64 = 0.5;
const LINE_STEP: f64 = 0.6;
/// A raised letter is smaller and higher than the letters it stands by.
const RAISED_SIZE: f64 = 0.85;
const RAISED_HEIGHT: f64 = 0.2;

/// Letters that belong together, and the baseline they stand on.
pub(crate) struct Joined {
    pub(crate) text: String,
    pub(crate) area: Rect,
    origin: Point,
    along: Vec2,
    em: f64,
}

impl Joined {
    /// Whether `next` stands on the same baseline and runs the same way.
    pub(crate) fn shares_line(&self, next: &Self) -> bool {
        let aside = (next.origin - self.origin).cross(self.along).abs();
        aside <= LINE_STEP * self.em.max(next.em) && self.along.dot(next.along) >= 0.9
    }
}

pub(crate) fn join(letters: Vec<Letter>) -> Vec<Joined> {
    let mut words = Vec::new();
    let mut open: Vec<Letter> = Vec::new();
    for letter in letters {
        let space = letter.text == " ";
        if space || open.last().is_some_and(|last| parted(last, &letter)) {
            words.extend(word(&open));
            open.clear();
        }
        if !space {
            open.push(letter);
        }
    }
    words.extend(word(&open));
    words
}

fn parted(last: &Letter, next: &Letter) -> bool {
    let em = last.em.max(next.em);
    let step = next.origin - (last.origin + last.along * last.advance);
    let forward = step.dot(last.along);
    forward > WORD_GAP * em
        || forward < -STEP_BACK * em
        || step.cross(last.along).abs() > LINE_STEP * em
        || last.along.dot(next.along) < 0.9
}

/// One word, with a caret before each raised number.
fn word(letters: &[Letter]) -> Option<Joined> {
    let mut main = letters.first()?;
    let mut area = main.area;
    let mut text = String::new();
    let mut high = false;
    for letter in letters {
        let now = raised(main, letter);
        if now && !high && starts_a_number(&letter.text) {
            text.push('^');
        }
        if !letter.text.is_empty() {
            high = now;
        }
        if !now && letter.em >= main.em {
            main = letter;
        }
        area = area.union(letter.area);
        text.push_str(&letter.text);
    }
    (!text.is_empty()).then_some(Joined {
        text,
        area,
        origin: main.origin,
        along: main.along,
        em: main.em,
    })
}

fn raised(main: &Letter, next: &Letter) -> bool {
    let up = (next.origin - main.origin).cross(main.along);
    next.em < RAISED_SIZE * main.em && up > RAISED_HEIGHT * main.em
}

fn starts_a_number(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_digit() || "+-\u{2212}\u{2013}".contains(first))
}
