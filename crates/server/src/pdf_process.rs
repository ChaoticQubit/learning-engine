//! The program reads PDF files in processes of its own, which are itself
//! started with [`WORD`].

use std::alloc::System;
use std::io::{stdin, stdout};
use std::sync::Arc;
use std::time::Duration;

use cap::Cap;
use engine::{LocalPdf, PdfLimits, ProcessPdf, serve_pdf};

pub(crate) const WORD: &str = "read-pdf";

/// Room for the largest book file beside the work on its pages.
const MOST_MEMORY: usize = 1 << 30;

/// Three times what the slowest real page took on a busy computer. The answer
/// holds the largest picture that can be asked for.
const LIMITS: PdfLimits = PdfLimits {
    open: Duration::from_secs(30),
    call: Duration::from_secs(30),
    answer: 256 << 20,
};

/// Without a limit until [`serve`] sets one.
#[global_allocator]
static MEMORY: Cap<System> = Cap::new(System, usize::MAX);

pub(crate) fn reader() -> Result<Arc<ProcessPdf>, String> {
    let program = std::env::current_exe();
    let program = program.map_err(|why| format!("cannot find this program: {why}"))?;
    let words = vec![WORD.into()];
    Ok(Arc::new(ProcessPdf::new(program, words, LIMITS)))
}

/// Reads one PDF file for the program that started this one.
pub(crate) fn serve() -> Result<(), String> {
    let limited = MEMORY.set_limit(MOST_MEMORY);
    limited.map_err(|()| "too much memory is in use already")?;
    let served = serve_pdf(LocalPdf, stdin().lock(), stdout());
    served.map_err(|why| format!("stopped reading the PDF: {why}"))
}
