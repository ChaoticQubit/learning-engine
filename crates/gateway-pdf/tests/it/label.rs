use std::sync::Arc;

use contract::PageIndex;
use gateway_pdf::{LONGEST_LABEL, PdfReader};

use crate::FakeReader;

#[test]
fn a_reader_that_looks_for_none_gives_no_label() {
    let document = FakeReader.open(Arc::from([1])).expect("a document");

    assert_eq!(document.label(PageIndex::new(0)), Ok(None));
    assert_eq!(LONGEST_LABEL, 32);
}
