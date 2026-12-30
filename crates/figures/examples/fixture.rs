//! Writes pages of a PDF as the compact JSON the tests read:
//! `FIGURES_PDF=book.pdf FIGURES_PAGES=10,27 cargo run -p figures --example
//! fixture`. Letters that follow each other on one baseline are one run. A
//! page written `12e` keeps only what stands at its head and foot, so a book
//! of few pages still shows what repeats.

use std::error::Error;
use std::sync::Arc;

use contract::PageIndex;
use gateway_pdf::{Frame, Letter, Mark, MarkKind, Marked, PageMarks, PdfReader};
use pdf_local::LocalPdf;
use serde_json::{Value, json};

/// Positions are written in tenths of a point.
fn tenths(at: f32) -> i64 {
    (at * 10.0).round() as i64
}

/// Letters on one baseline, in one size and direction. Where the next one does
/// not start where the last one ended, the gap is written down.
struct Run {
    start: (f32, f32),
    along: (f32, f32),
    size: f32,
    /// How far the frames reach to each side of the baseline.
    sides: [f32; 2],
    reached: f32,
    texts: Vec<String>,
    advances: Vec<i64>,
    gaps: Vec<[i64; 2]>,
}

/// How far a point lies along the baseline of a run and how far beside it.
fn seen(run: &Run, (x, y): (f32, f32)) -> (f32, f32) {
    let (across, down) = (x - run.start.0, y - run.start.1);
    (
        across * run.along.0 + down * run.along.1,
        down * run.along.0 - across * run.along.1,
    )
}

/// How far the frame of a letter reaches to each side of the run's baseline.
fn reach(run: &Run, letter: &Letter) -> [f32; 2] {
    let frame = letter.frame;
    let one = seen(run, (frame.left(), frame.top())).1;
    let other = seen(run, (frame.right(), frame.bottom())).1;
    [one.min(other), one.max(other)]
}

impl Run {
    fn new(letter: &Letter) -> Self {
        Self {
            start: letter.baseline.start,
            along: letter.baseline.along,
            size: letter.size,
            sides: [0.0, 0.0],
            reached: 0.0,
            texts: Vec::new(),
            advances: Vec::new(),
            gaps: Vec::new(),
        }
    }

    fn takes(&self, letter: &Letter) -> bool {
        let level = seen(self, letter.baseline.start).1.abs() < 0.5;
        level && self.size == letter.size && self.along == letter.baseline.along
    }

    fn add(&mut self, letter: &Letter) {
        let gap = tenths(seen(self, letter.baseline.start).0 - self.reached);
        if gap != 0 {
            self.gaps.push([self.texts.len() as i64, gap]);
        }
        let advance = tenths(letter.baseline.advance);
        self.reached += (gap + advance) as f32 / 10.0;
        let [one, other] = reach(self, letter);
        self.sides = [self.sides[0].min(one), self.sides[1].max(other)];
        self.texts.push(letter.text.clone());
        self.advances.push(advance);
    }

    fn written(&self) -> Value {
        let single = self.texts.iter().all(|text| text.chars().count() == 1);
        let text = if single {
            json!(self.texts.concat())
        } else {
            json!(self.texts)
        };
        let (x, y) = self.start;
        let along = [self.along.0, self.along.1];
        json!([
            [tenths(x), tenths(y), tenths(self.size)],
            along,
            self.sides.map(tenths),
            text,
            self.advances,
            self.gaps
        ])
    }
}

fn runs(letters: &[Letter]) -> Vec<Value> {
    let mut runs: Vec<Run> = Vec::new();
    for letter in letters {
        match runs.last_mut().filter(|run| run.takes(letter)) {
            Some(run) => run.add(letter),
            None => {
                let mut run = Run::new(letter);
                run.add(letter);
                runs.push(run);
            }
        }
    }
    runs.iter().map(Run::written).collect()
}

fn mark(mark: &Mark) -> Value {
    let kind = match mark.kind {
        MarkKind::Picture => 0,
        MarkKind::Stroke => 1,
        MarkKind::Fill => 2,
    };
    let frame = mark.frame;
    let sides = [frame.left(), frame.top(), frame.right(), frame.bottom()];
    let [left, top, right, bottom] = sides.map(tenths);
    json!([kind, left, top, right, bottom])
}

/// The share of the height that the head and the foot of a page take.
const EDGE: f32 = 0.09;

fn page(number: u32, marked: &Marked, edges_only: bool) -> Value {
    let size = marked.size();
    let kept = |frame: Frame| {
        let head = frame.bottom() < EDGE * size.height;
        !edges_only || head || frame.top() > (1.0 - EDGE) * size.height
    };
    let letters: Vec<Letter> = marked
        .letters()
        .iter()
        .filter(|letter| kept(letter.frame))
        .cloned()
        .collect();
    let marks = marked.marks().iter().filter(|mark| kept(mark.frame));
    let marks: Vec<Value> = marks.map(mark).collect();
    json!({
        "page": number,
        "size": [size.width, size.height],
        "runs": runs(&letters),
        "marks": marks,
    })
}

/// The two long dashes are written as escapes, as no file here holds them.
fn escaped(json: &str) -> String {
    json.replace('\u{2013}', "\\u2013")
        .replace('\u{2014}', "\\u2014")
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::var("FIGURES_PDF")?;
    let wanted = std::env::var("FIGURES_PAGES")?;
    let document = LocalPdf.open(Arc::from(std::fs::read(path)?))?;
    let mut pages = Vec::new();
    for number in wanted.split(',') {
        let edges_only = number.ends_with('e');
        let number: u32 = number.trim_end_matches('e').parse()?;
        let index = PageIndex::new(number.checked_sub(1).ok_or("pages count from 1")?);
        let PageMarks::Read(marked) = document.marks(index)? else {
            return Err(format!("page {number} cannot be read").into());
        };
        pages.push(page(number, &marked, edges_only));
    }
    println!("{}", escaped(&json!(pages).to_string()));
    Ok(())
}
