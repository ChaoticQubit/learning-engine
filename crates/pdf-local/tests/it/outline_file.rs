//! Small books with a table of contents, written by hand.

use crate::empty_pages::book;
use crate::pdf_file::open;
use gateway_pdf::{Outline, OutlineEntry};

/// Three pages of 200 by 100 points as the objects 3, 4 and 5.
pub(crate) const PLAIN: [&str; 3] = ["", "", ""];

/// Three pages and an outline of `items` side by side, each the entries of its
/// dictionary. `extra` are the objects numbered from 6.
pub(crate) fn listed(catalog: &str, extra: &[String], items: &[String]) -> Vec<u8> {
    let root = 6 + extra.len();
    let mut objects = extra.to_vec();
    objects.push(format!("<< /First {} 0 R >>", root + 1));
    for (at, item) in items.iter().enumerate() {
        let next = if at + 1 < items.len() {
            format!("/Next {} 0 R", root + at + 2)
        } else {
            String::new()
        };
        objects.push(format!("<< {item} {next} >>"));
    }
    let catalog = format!("/Outlines {root} 0 R {catalog}");
    book(&PLAIN, &catalog, &objects)
}

pub(crate) fn item(title: &str, more: &str) -> String {
    format!("/Title ({title}) {more}")
}

/// An entry that opens the second page.
pub(crate) fn good(title: &str) -> String {
    item(title, "/Dest [4 0 R /Fit]")
}

pub(crate) fn outline(pdf: Vec<u8>) -> Outline {
    let document = open(pdf).expect("a document");
    document.outline().expect("an outline")
}

/// Each entry as its title, level and page.
pub(crate) fn lines(outline: &Outline) -> Vec<(&str, u8, u32)> {
    let line = |entry: &OutlineEntry| (entry.level(), entry.page().get());
    let entries = outline.entries().iter();
    entries
        .map(|entry| (entry.title(), line(entry).0, line(entry).1))
        .collect()
}
