use std::sync::Arc;

use contract::PageIndex;
use gateway_store::{FilmedPage, PageReading, StoreError};

use crate::halt::Halt;
use crate::page::read_page;
use crate::progress::{Moment, Progress, Unit, units};
use crate::run::Open;
use crate::two::Two;

/// Finds the marks of every page that is not kept yet and keeps them, one page
/// at a time. A page kept twice gives the same rows.
pub(crate) async fn keep_pages(open: &Open<'_>, progress: &mut Progress) -> Result<(), Halt> {
    let moments: Arc<[Moment]> = progress.moments.clone().unwrap_or_default().into();
    let units = units(&moments);
    let left = (0..).zip(units).skip(progress.done as usize).collect();
    let (book, video) = (open.book.clone(), open.video.clone());
    let (reader, id) = (open.held.parts.reader.clone(), open.held.video);
    let mut pages = Two::new(left, move |(number, unit): (u32, Unit)| {
        let reading = match unit {
            Unit::Unknown { several: true } => PageReading::SeveralPages,
            Unit::Unknown { several: false } => PageReading::NotReadable,
            Unit::Page { page, moments: of } => {
                let of_page: Vec<Moment> = of.iter().map(|&at| moments[at]).collect();
                let source = (video.as_ref(), reader.as_ref(), book.as_ref());
                read_page(source, id, PageIndex::new(page), &of_page)?
            }
        };
        FilmedPage::new(number, reading).map_err(Halt::failed)
    });
    while let Some(page) = pages.next().await? {
        let page = page?;
        open.held.save(progress).await?;
        let kept = open
            .held
            .parts
            .marks
            .keep_page(&open.held.scope, open.held.video, &page);
        kept.await.map_err(|why| match why {
            StoreError::NotFound => Halt::Gone,
            why => why.into(),
        })?;
        progress.done = page.number() + 1;
        open.held.save(progress).await?;
    }
    Ok(())
}
