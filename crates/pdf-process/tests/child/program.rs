//! The program the tests start. Its first word picks what it does; in `serve`
//! mode the number of a page picks the fault.

mod fake;
mod marked;

use std::io::{self, stdin, stdout};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use contract::PageIndex;
use gateway_pdf::{PdfError, PdfReader};
use pdf_process::{Limits, ProcessPdf, serve};

use crate::fake::{Fake, STAY};

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let done = match words.next().as_deref() {
        Some("serve") => serve_fake(),
        Some("alone") if inherited_nothing() => serve_fake(),
        Some("deaf") => sleep_for_good(),
        Some("app") => app(words.next(), words.next()),
        _ => Err(io::ErrorKind::InvalidInput.into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn inherited_nothing() -> bool {
    std::env::vars_os().all(|(name, _)| cfg!(windows) && name.eq_ignore_ascii_case("SystemRoot"))
}

fn serve_fake() -> io::Result<()> {
    serve(Fake, stdin().lock(), stdout())?;
    if STAY.get().is_some() {
        sleep_for_good()?;
    }
    Ok(())
}

fn sleep_for_good() -> io::Result<()> {
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

/// An app with one open document, for a test that kills it. With a page it
/// is in the middle of reading that page when it is killed.
fn app(address: Option<String>, page: Option<String>) -> io::Result<()> {
    let program: PathBuf = std::env::current_exe()?;
    let long = Duration::from_secs(600);
    let limits = Limits {
        open: long,
        call: long,
        answer: 1024,
    };
    let reader = ProcessPdf::new(program, vec!["serve".into()], limits);
    let file: Arc<[u8]> = address.unwrap_or_default().into_bytes().into();
    let document = reader.open(file).map_err(lost)?;
    if let Some(page) = page.and_then(|page| page.parse().ok()) {
        document.words(PageIndex::new(page)).map_err(lost)?;
    }
    sleep_for_good()
}

fn lost(why: PdfError) -> io::Error {
    io::Error::other(why)
}
