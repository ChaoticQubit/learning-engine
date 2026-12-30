use std::sync::Arc;

use gateway_pdf::{PdfDocument, PdfError, PdfReader};
use hayro::hayro_syntax::{DecryptionError, LoadPdfError, Pdf};

use crate::document::LocalDocument;
use crate::shielded::shielded;

/// Reads PDF files in the process that asks, which puts no limit on the memory
/// one takes. A file that is not trusted belongs in a process of its own with
/// such a limit, as the server starts through `pdf-process`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalPdf;

impl PdfReader for LocalPdf {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        shielded(|| {
            let pdf = Pdf::new(Arc::new(pdf)).map_err(refusal)?;
            Ok(Box::new(LocalDocument::new(pdf)?) as Box<dyn PdfDocument>)
        })
    }
}

fn refusal(error: LoadPdfError) -> PdfError {
    match error {
        LoadPdfError::Decryption(DecryptionError::PasswordProtected) => PdfError::Locked,
        _ => PdfError::Damaged,
    }
}
