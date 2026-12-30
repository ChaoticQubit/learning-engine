//! The figures of one PDF as JSON: `FIGURES_PDF=book.pdf cargo run --release
//! -p figures --example find`. It reads the file in this process, without the
//! memory limit the app has, so give it only files you trust.

use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use contract::PageIndex;
use figures::{Figure, Found, Kind, Survey};
use gateway_pdf::{Frame, PageMarks, PdfDocument, PdfReader};
use pdf_local::LocalPdf;
use serde_json::{Value, json};

/// How long reading the pages took, and finding in them.
#[derive(Default)]
struct Spent {
    reading: Duration,
    finding: Duration,
}

fn each_page(
    document: &dyn PdfDocument,
    spent: &mut Spent,
    mut take: impl FnMut(PageIndex, &PageMarks),
) -> Result<(), Box<dyn Error>> {
    for page in (0..document.page_count()).map(PageIndex::new) {
        let start = Instant::now();
        let marks = document.marks(page)?;
        let read = Instant::now();
        take(page, &marks);
        spent.reading += read - start;
        spent.finding += read.elapsed();
    }
    Ok(())
}

fn find(document: &dyn PdfDocument, spent: &mut Spent) -> Result<Found, Box<dyn Error>> {
    let mut survey = Survey::new();
    each_page(document, spent, |_, marks| survey.page(marks))?;
    let mut finder = survey.finder();
    each_page(document, spent, |page, marks| {
        finder.page(page, marks);
    })?;
    let start = Instant::now();
    let found = finder.finish();
    spent.finding += start.elapsed();
    Ok(found)
}

fn sides(frame: Frame) -> [f32; 4] {
    [frame.left(), frame.top(), frame.right(), frame.bottom()]
}

fn figure(one: &Figure) -> Value {
    let kind = match one.kind {
        Kind::Figure => "F",
        Kind::Table => "T",
    };
    let mentions: Vec<Value> = one
        .mentions
        .iter()
        .map(|said| json!({"page": said.page.get() + 1, "sentence": said.sentence}))
        .collect();
    json!({
        "page": one.page.get() + 1,
        "kind": kind,
        "number": one.label,
        "caption": one.caption,
        "frame": sides(one.frame),
        "mentions": mentions,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::var("FIGURES_PDF")?;
    let document = LocalPdf.open(Arc::from(std::fs::read(path)?))?;
    let mut spent = Spent::default();
    let found = find(document.as_ref(), &mut spent)?;
    let loose: Vec<Value> = found
        .loose
        .iter()
        .map(|one| json!({"page": one.page.get() + 1, "frame": sides(one.frame)}))
        .collect();
    let figures: Vec<Value> = found.figures.iter().map(figure).collect();
    eprintln!(
        "pages {}, figures {}, without a sentence {}, loose {}, reading {:?}, finding {:?}",
        document.page_count(),
        figures.len(),
        found
            .figures
            .iter()
            .filter(|one| one.mentions.is_empty())
            .count(),
        loose.len(),
        spent.reading,
        spent.finding,
    );
    println!("{}", json!({"figures": figures, "loose": loose}));
    Ok(())
}
