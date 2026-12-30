//! The figures of one book, read here and through a process of its own. The
//! test is its own program: started with `serve` it is that process.

use std::io::{self, stdin, stdout};
use std::sync::Arc;
use std::time::Duration;

use contract::PageIndex;
use figures::{Found, Survey};
use gateway_pdf::{PageMarks, PdfReader};
use pdf_local::LocalPdf;
use pdf_process::{Limits, ProcessPdf, serve};
use testkit::pdf::with_a_figure;

const SERVE: &str = "serve";

fn main() -> io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some(SERVE) {
        return serve(LocalPdf, stdin().lock(), stdout());
    }
    the_process_changes_nothing_of_what_is_found()
}

fn the_process_changes_nothing_of_what_is_found() -> io::Result<()> {
    let long = Duration::from_secs(30);
    let limits = Limits {
        open: long,
        call: long,
        answer: 1 << 20,
    };
    let process = ProcessPdf::new(std::env::current_exe()?, vec![SERVE.into()], limits);
    let book: Arc<[u8]> = with_a_figure().into();

    let (marks_here, found_here) = found(&LocalPdf, Arc::clone(&book));
    let (marks_there, found_there) = found(&process, book);

    assert!(matches!(marks_here.as_slice(), [PageMarks::Read(_)]));
    assert_eq!(found_here.figures.len(), 1);
    assert_eq!(marks_there, marks_here);
    assert_eq!(found_there, found_here);
    Ok(())
}

/// Both passes of the finder over every page.
fn found(reader: &dyn PdfReader, book: Arc<[u8]>) -> (Vec<PageMarks>, Found) {
    let document = reader.open(book).expect("the book opens");
    let pages = || (0..document.page_count()).map(PageIndex::new);
    let read = |page| document.marks(page).expect("marks");
    let marks: Vec<PageMarks> = pages().map(read).collect();
    let mut survey = Survey::new();
    marks.iter().for_each(|page| survey.page(page));
    let mut finder = survey.finder();
    pages().for_each(|page| {
        finder.page(page, &read(page));
    });
    (marks, finder.finish())
}
