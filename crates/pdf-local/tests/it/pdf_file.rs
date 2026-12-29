//! Small PDF files written by hand, so that no file of others is kept here.

use std::sync::Arc;

use contract::PageIndex;
use gateway_pdf::{PdfDocument, PdfError, PdfReader};
use pdf_local::LocalPdf;

pub(crate) const FIRST: PageIndex = PageIndex::new(0);

/// One page: its boxes, its turn and what is written on it.
pub(crate) struct Page {
    pub(crate) size: &'static str,
    pub(crate) more: &'static str,
    /// Fonts beside `F1`, as entries of the font dictionary.
    pub(crate) fonts: &'static str,
    pub(crate) content: String,
}

pub(crate) fn page(size: &'static str, content: impl Into<String>) -> Page {
    Page {
        size,
        more: "",
        fonts: "",
        content: content.into(),
    }
}

pub(crate) fn stream(content: &str) -> String {
    let length = content.len();
    format!("<< /Length {length} >>\nstream\n{content}\nendstream")
}

/// The header, the objects numbered from 1, the table of their places and the trailer.
fn file(objects: &[String], trailer: &str) -> Vec<u8> {
    let mut out = String::from("%PDF-1.7\n");
    let mut places = String::new();
    for (index, body) in objects.iter().enumerate() {
        places.push_str(&format!("{:010} 00000 n \n", out.len()));
        out.push_str(&format!("{} 0 obj\n{body}\nendobj\n", index + 1));
    }
    let table = out.len();
    let count = objects.len() + 1;
    out.push_str(&format!("xref\n0 {count}\n0000000000 65535 f \n{places}"));
    out.push_str(&format!(
        "trailer\n<< /Size {count} /Root 1 0 R {trailer} >>\nstartxref\n{table}\n%%EOF\n"
    ));
    out.into_bytes()
}

/// A document of these pages, with Helvetica as the font `F1`.
pub(crate) fn document(pages: &[Page], trailer: &str) -> Vec<u8> {
    document_with(pages, trailer, &[])
}

/// As `document`, with `extra` as the objects numbered from 4.
pub(crate) fn document_with(pages: &[Page], trailer: &str, extra: &[String]) -> Vec<u8> {
    let first = 4 + extra.len();
    let kids: Vec<String> = (0..pages.len())
        .map(|at| format!("{} 0 R", first + at * 2))
        .collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ];
    objects.extend_from_slice(extra);
    for (at, page) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [{}] {} /Contents {} 0 R \
             /Resources << /Font << /F1 3 0 R {} >> >> >>",
            page.size,
            page.more,
            first + 1 + at * 2,
            page.fonts
        ));
        objects.push(stream(&page.content));
    }
    file(&objects, trailer)
}

pub(crate) fn open(bytes: Vec<u8>) -> Result<Box<dyn PdfDocument>, PdfError> {
    LocalPdf.open(Arc::from(bytes))
}

pub(crate) fn opened(page: Page) -> Box<dyn PdfDocument> {
    open(document(&[page], "")).expect("the sample opens")
}
