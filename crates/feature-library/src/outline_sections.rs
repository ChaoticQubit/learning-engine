use std::collections::BTreeMap;

use contract::{PageIndex, Place};
use gateway_pdf::{OutlineEntry, PageWords, PdfError};
use gateway_store::StoredSection;

use crate::LibraryError;
use crate::read_book::Reading;
use crate::roles::{Heading, roles};
use crate::start::character_at;

/// The words of the pages that were asked for, `None` for one that cannot be
/// read.
type Pages = BTreeMap<PageIndex, Option<PageWords>>;

impl Reading<'_> {
    /// The sections of the table of contents of the file, or `None` when a
    /// document that was lost left them unknown. A table that cannot be read
    /// is none. An entry past the last page is left out.
    pub(crate) fn sections(&mut self) -> Result<Option<Vec<StoredSection>>, LibraryError> {
        let outline = match self.asked(|document| document.outline())? {
            Err(PdfError::Lost) => return Ok(None),
            outline => outline.unwrap_or_default(),
        };
        let count = self.page_count();
        let kept = outline.entries().iter();
        let entries: Vec<&OutlineEntry> = kept.filter(|entry| entry.page().get() < count).collect();
        let Some(starts) = self.starts(&entries)? else {
            return Ok(None);
        };
        let headings: Vec<Heading<'_>> = entries.iter().map(|entry| heading(entry)).collect();
        let made = entries.iter().zip(roles(&headings)).zip(starts);
        Ok(Some(
            made.map(|((entry, role), start)| StoredSection {
                title: entry.title().to_owned(),
                level: entry.level(),
                role,
                start,
            })
            .collect(),
        ))
    }

    /// Where each entry starts. The words of a page are asked for only when an
    /// entry names a height on it.
    fn starts(&mut self, entries: &[&OutlineEntry]) -> Result<Option<Vec<Place>>, LibraryError> {
        let mut pages = Pages::new();
        let mut starts = Vec::new();
        for entry in entries {
            let page = entry.page();
            let high = entry.spot().and_then(|spot| spot.down()).is_some();
            if high && !pages.contains_key(&page) {
                self.in_time()?;
                match self.asked(|document| document.words(page))? {
                    Err(PdfError::Lost) => return Ok(None),
                    words => pages.insert(page, words.ok()),
                };
            }
            let words = pages.get(&page).and_then(Option::as_ref);
            let character = words.map_or(0, |words| character_at(words.words(), entry.spot()));
            starts.push(Place { page, character });
        }
        Ok(Some(starts))
    }
}

fn heading(entry: &OutlineEntry) -> Heading<'_> {
    Heading {
        title: entry.title(),
        level: entry.level(),
    }
}
