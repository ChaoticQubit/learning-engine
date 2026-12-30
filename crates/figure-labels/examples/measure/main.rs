//! Places labels in the figures of real books and counts how that went.
//!
//! `measure <figures.tsv> <out> <words|blocks>`. A row of the list is a PDF, a
//! page from 0, the four sides of a figure in points and, for a scan, the
//! labels to look for, separated by `|`. Without labels they are taken from
//! the text of the PDF, which also says where they truly stand.

mod bmp;
mod judge;
mod run;
mod truth;

use std::collections::BTreeMap;
use std::sync::Arc;

use contract::PageIndex;
use gateway_ocr::TextReader;
use gateway_pdf::{Frame, PdfDocument, PdfReader};
use ocr_apple::AppleReader;

use crate::judge::Tally;
use crate::truth::{Grain, Wanted};

/// The widths that are compared.
const WIDTHS: [u32; 3] = [900, 1_200, 1_500];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [list, out, grain] = args.as_slice() else {
        panic!("measure <figures.tsv> <out> <words|blocks>");
    };
    let grain = match grain.as_str() {
        "words" => Grain::Words,
        _ => Grain::Blocks,
    };
    let reader = AppleReader::default();
    reader.warm_up().expect("text recognition on this machine");
    let mut books: BTreeMap<String, Box<dyn PdfDocument>> = BTreeMap::new();
    let mut tallies: BTreeMap<(String, u32), Tally> = BTreeMap::new();
    let list = std::fs::read_to_string(list).expect("the list of figures");
    for (number, row) in list.lines().enumerate() {
        let (path, page, frame, named) = figure(row);
        let book = books.entry(path.clone()).or_insert_with(|| opened(&path));
        let wanted = Wanted::of(book.as_ref(), (page, frame), named, grain);
        let name = path.rsplit('/').nth(1).unwrap_or("pdf").to_owned();
        for width in WIDTHS {
            let figure = run::Figure {
                book: book.as_ref(),
                page,
                frame,
                width,
                tag: format!("{out}/{name}-{number}-{width}"),
            };
            let tally = tallies.entry((name.clone(), width)).or_default();
            figure.run(&reader, &wanted, tally);
        }
    }
    judge::report(&tallies);
}

fn figure(row: &str) -> (String, PageIndex, Frame, Option<&str>) {
    let mut cells = row.split('\t');
    let mut cell = || cells.next().expect("a cell");
    let path = cell().to_owned();
    let page = PageIndex::new(cell().parse().expect("a page"));
    let mut side = || cell().parse().expect("a side");
    let frame = Frame::new(side(), side(), side(), side()).expect("a frame");
    let named = cells.next().filter(|named| !named.is_empty());
    (path, page, frame, named)
}

fn opened(path: &str) -> Box<dyn PdfDocument> {
    let bytes: Arc<[u8]> = std::fs::read(path).expect("the PDF").into();
    pdf_local::LocalPdf.open(bytes).expect("a PDF")
}
