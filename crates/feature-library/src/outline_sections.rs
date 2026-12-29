use contract::{PageIndex, Place};
use gateway_pdf::{OutlineEntry, PageWords, PdfError};
use gateway_store::StoredSection;

use crate::LibraryError;
use crate::read_book::Reading;
use crate::roles::{Heading, roles};
use crate::start::character_at;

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
    /// entry names a height on it, and those of one page are held at a time.
    fn starts(&mut self, entries: &[&OutlineEntry]) -> Result<Option<Vec<Place>>, LibraryError> {
        let mut starts: Vec<Place> = entries.iter().map(|entry| top(entry.page())).collect();
        let mut by_page: Vec<_> = entries.iter().zip(&mut starts).collect();
        by_page.retain(|(entry, _)| entry.spot().and_then(|spot| spot.down()).is_some());
        by_page.sort_by_key(|(entry, _)| entry.page());
        for on_page in by_page.chunk_by_mut(|(one, _), (next, _)| one.page() == next.page()) {
            self.in_time()?;
            let page = on_page[0].0.page();
            let words: PageWords = match self.asked(|document| document.words(page))? {
                Err(PdfError::Lost) => return Ok(None),
                Err(_) => continue,
                Ok(words) => words,
            };
            for (entry, start) in on_page {
                start.character = character_at(&words, entry.title(), entry.spot());
            }
        }
        Ok(Some(starts))
    }
}

fn top(page: PageIndex) -> Place {
    Place { page, character: 0 }
}

fn heading(entry: &OutlineEntry) -> Heading<'_> {
    Heading {
        title: entry.title(),
        level: entry.level(),
    }
}
