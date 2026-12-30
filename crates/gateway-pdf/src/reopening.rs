use std::sync::Arc;
use std::time::Instant;

use crate::{PdfDocument, PdfError, PdfReader};

/// A page that loses its document each time costs two, so three such pages do
/// not end the reading of a file.
const MOST_REOPENINGS: u32 = 6;

/// A file that is read for a long while, and opened again when its document
/// is lost.
pub struct Reopening<'a> {
    reader: &'a dyn PdfReader,
    pdf: &'a Arc<[u8]>,
    document: Box<dyn PdfDocument>,
    reopenings: u32,
    end: Instant,
}

impl<'a> Reopening<'a> {
    /// Nothing waits past `end`, and nothing is opened again after it.
    pub fn open(
        reader: &'a dyn PdfReader,
        pdf: &'a Arc<[u8]>,
        end: Instant,
    ) -> Result<Self, PdfError> {
        Ok(Self {
            reader,
            pdf,
            document: reader.open_until(Arc::clone(pdf), end)?,
            reopenings: 0,
            end,
        })
    }

    pub fn document(&self) -> &dyn PdfDocument {
        self.document.as_ref()
    }

    pub fn end(&self) -> Instant {
        self.end
    }

    /// Whether the file has lost its document as often as it may, which says
    /// something of the file.
    pub fn used_up(&self) -> bool {
        self.reopenings == MOST_REOPENINGS
    }

    /// The answer of the document, or why the file is given up. A document may
    /// be lost for a reason that is not the question, so it is then asked once
    /// more.
    pub fn ask<T>(
        &mut self,
        ask: impl Fn(&dyn PdfDocument) -> Result<T, PdfError>,
    ) -> Result<Result<T, PdfError>, PdfError> {
        let ending = |answer: &Result<T, PdfError>| {
            let why = answer.as_ref().err().copied();
            why.filter(|why| why.ends_the_document())
        };
        let mut answer = ask(self.document.as_ref());
        if let Some(why) = ending(&answer) {
            self.reopen(why)?;
            answer = ask(self.document.as_ref());
            if let Some(why) = ending(&answer) {
                self.reopen(why)?;
            }
        }
        Ok(answer)
    }

    /// A lost document gives nothing more, so it is replaced by a new one.
    /// When it has been too often, or the time is up, the file is given up.
    fn reopen(&mut self, why: PdfError) -> Result<(), PdfError> {
        if Instant::now() >= self.end || self.reopenings == MOST_REOPENINGS {
            return Err(why);
        }
        self.reopenings += 1;
        self.document = self.reader.open_until(Arc::clone(self.pdf), self.end)?;
        Ok(())
    }
}
