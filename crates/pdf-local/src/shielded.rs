use std::panic::{AssertUnwindSafe, catch_unwind};

use gateway_pdf::PdfError;

/// Runs work of the PDF library and turns a panic in it into `Failed`, because
/// one bad file must not take the app down.
pub(crate) fn shielded<T>(work: impl FnOnce() -> Result<T, PdfError>) -> Result<T, PdfError> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or(Err(PdfError::Failed))
}
