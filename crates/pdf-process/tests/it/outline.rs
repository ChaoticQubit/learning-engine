use gateway_pdf::{MOST_ENTRIES, Outline, PdfError, PdfReader};
use pdf_process::{Limits, ProcessPdf};

use crate::{LONG, child, open, reader, text};

/// The outline of the fake for this file, read through a pipe that takes
/// answers of at most `answer` bytes.
fn outline(file: &str, answer: usize) -> Result<Outline, PdfError> {
    let limits = Limits {
        open: LONG,
        call: LONG,
        answer,
    };
    let reader = ProcessPdf::new(child(), vec!["serve".into()], limits);
    let document = reader.open(file.as_bytes().into()).expect("a document");
    document.outline()
}

/// What a child that does not keep the promises of an outline would send.
fn sent(entries: &[(&str, u8, &str)]) -> String {
    let entry = |(title, level, spot): &(&str, u8, &str)| {
        format!(r#"{{"title":"{title}","level":{level},"page":0,"spot":{spot}}}"#)
    };
    let entries: Vec<String> = entries.iter().map(entry).collect();
    format!(r#"sends:{{"Ok":[{}]}}"#, entries.join(","))
}

#[test]
fn an_outline_arrives_as_the_reader_gave_it() {
    let made = outline("Überblick 漢", 4096).expect("an outline");

    let entries = made.entries().iter();
    let lines: Vec<_> = entries
        .map(|entry| (entry.title(), entry.level(), entry.page().get()))
        .collect();
    assert_eq!(lines, [("Überblick 漢", 0, 7), ("Überblick 漢", 1, 8)]);
    let spots = made.entries().iter().map(|entry| entry.spot());
    let spots: Vec<_> = spots
        .map(|spot| spot.map(|spot| (spot.across(), spot.down())))
        .collect();
    assert_eq!(spots, [Some((None, Some(0.25))), None]);
}

#[test]
fn a_refused_outline_leaves_the_document() {
    let document = open(&reader(), "refused").expect("a document");

    assert_eq!(document.outline(), Err(PdfError::Damaged));
    assert_eq!(text(document.as_ref(), 0), Ok("refused".to_owned()));
}

#[test]
fn an_outline_larger_than_an_answer_ends_the_document() {
    assert_eq!(outline("much", 4096), Err(PdfError::Lost));
}

#[test]
fn an_outline_no_reader_may_give_ends_the_document() {
    let whole = sent(&[("a", 0, "null"), ("b", 1, "[0.5,null]")]);
    assert_eq!(
        outline(&whole, 4096).map(|made| made.entries().len()),
        Ok(2)
    );
    let many = vec![("a", 0, "null"); MOST_ENTRIES + 1];
    let cases = [
        sent(&many),
        sent(&[("a", 1, "null")]),
        sent(&[(r"a\nb", 0, "null")]),
        sent(&[(&"a".repeat(301), 0, "null")]),
        sent(&[("a", 0, "[null,null]")]),
        sent(&[("a", 0, "[1.5,null]")]),
    ];

    for (row, file) in cases.iter().enumerate() {
        assert_eq!(outline(file, 1 << 20), Err(PdfError::Lost), "row {row}");
    }
}
