use contract::{PageIndex, PageSize};
use gateway_pdf::{LONGEST_LABEL, PdfError};

use crate::{open, reader};

/// The answer of the fake for the first page is the whole file, for the second
/// none, and for every other a refusal.
fn label(file: &str, page: u32) -> Result<Option<String>, PdfError> {
    let document = open(&reader(), file).expect("a document");
    document.label(PageIndex::new(page))
}

#[test]
fn a_label_arrives_as_the_reader_gave_it() {
    let longest = "é".repeat(LONGEST_LABEL);

    assert_eq!(label(&longest, 0), Ok(Some(longest.clone())));
    assert_eq!(label("a", 1), Ok(None));
    assert_eq!(label("a", 2), Err(PdfError::Damaged));
}

#[test]
fn a_label_no_reader_may_give_ends_the_document() {
    let long = "a".repeat(LONGEST_LABEL + 1);
    for wrong in [long.as_str(), "a\nb"] {
        assert_eq!(label(wrong, 0), Err(PdfError::Lost), "{wrong:?}");
    }
}

#[test]
fn the_sizes_of_all_pages_arrive_in_one_answer() {
    let document = open(&reader(), "four").expect("a document");
    let sizes = document.sizes().expect("the sizes");
    let shape = PageSize {
        width: 4.0,
        height: 100.0,
    };
    assert_eq!(sizes, vec![shape; document.page_count() as usize]);
}
