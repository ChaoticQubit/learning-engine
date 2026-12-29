use std::sync::Arc;

use contract::{LongestSide, PageIndex, PageSize, PageView, PageWord, Picture};
use gateway_pdf::PdfDocument;

use crate::LibraryError;

/// One book that is open. Keep it to show the next page fast; a clone shares it.
#[derive(Clone)]
pub struct OpenBook {
    document: Arc<dyn PdfDocument>,
}

impl OpenBook {
    pub(crate) fn new(document: Box<dyn PdfDocument>) -> Self {
        Self {
            document: Arc::from(document),
        }
    }

    pub fn page_count(&self) -> u32 {
        self.document.page_count()
    }

    pub fn sizes(&self) -> Result<Vec<PageSize>, LibraryError> {
        Ok(self.document.sizes()?)
    }

    pub fn page(&self, index: PageIndex) -> Result<PageView, LibraryError> {
        let page = self.document.words(index)?;
        let words = page.words().iter().map(|word| PageWord {
            range: word.range,
            place: word.place,
        });
        Ok(PageView {
            words: words.collect(),
            text: page.text().to_owned(),
        })
    }

    pub fn picture(
        &self,
        index: PageIndex,
        longest_side: LongestSide,
    ) -> Result<Picture, LibraryError> {
        Ok(self.document.picture(index, longest_side)?)
    }
}
