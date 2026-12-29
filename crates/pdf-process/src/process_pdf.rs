use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use gateway_pdf::{PdfDocument, PdfError, PdfReader};

use crate::document::ProcessDocument;
use crate::limits::{Limits, no_later_than};
use crate::process::Process;
use crate::wire::Answer;

/// Reads each document in a process of its own, started as `program` with
/// `words`. That program hands its input and output to [`crate::serve`].
pub struct ProcessPdf {
    program: PathBuf,
    words: Vec<OsString>,
    limits: Limits,
}

impl ProcessPdf {
    pub fn new(program: PathBuf, words: Vec<OsString>, limits: Limits) -> Self {
        Self {
            program,
            words,
            limits,
        }
    }

    fn start(&self, pdf: &[u8], end: Option<Instant>) -> io::Result<(Process, Answer<u32>)> {
        let mut process = Process::start(&self.program, &self.words, self.limits.answer)?;
        let pages = process.within(no_later_than(self.limits.open, end), |pipes| {
            pipes.send(pdf)?;
            pipes.value()
        })?;
        Ok((process, pages))
    }

    fn document(&self, pdf: &[u8], end: Option<Instant>) -> Result<Box<dyn PdfDocument>, PdfError> {
        let (process, pages) = self.start(pdf, end).map_err(|_| PdfError::Lost)?;
        let document = ProcessDocument::new(process, pages?, self.limits.call, end);
        Ok(Box::new(document))
    }
}

impl PdfReader for ProcessPdf {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.document(&pdf, None)
    }

    fn open_until(&self, pdf: Arc<[u8]>, end: Instant) -> Result<Box<dyn PdfDocument>, PdfError> {
        self.document(&pdf, Some(end))
    }
}
