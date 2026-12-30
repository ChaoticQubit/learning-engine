use std::time::Duration;

use align::Found;

use crate::book::Book;
use crate::halt::Halt;
use crate::progress::{Progress, Seen};
use crate::read::{Text, read};
use crate::run::Open;
use crate::two::Two;

/// Takes the still of every moment that is not read yet and says which page it
/// shows. Each is saved, so a stop loses at most the two being read.
pub(crate) async fn read_moments(open: &Open<'_>, progress: &mut Progress) -> Result<(), Halt> {
    let moments = progress.moments.iter().flatten().enumerate();
    let unread: Vec<(usize, Duration)> = moments
        .filter(|(_, moment)| moment.seen.is_none())
        .map(|(number, moment)| (number, moment.at))
        .collect();
    let (book, video) = (open.book.clone(), open.video.clone());
    let reader = open.held.parts.reader.clone();
    let mut reading = Two::new(unread, move |(number, at)| {
        let still = video.still(at).map_err(Halt::failed)?;
        let text = read(reader.as_ref(), &still)?;
        Ok::<_, Halt>((number, seen(&book, text)))
    });
    while let Some(read) = reading.next().await? {
        let (number, seen) = read?;
        let moments = progress.moments.iter_mut().flatten();
        if let Some(moment) = moments.into_iter().nth(number) {
            moment.seen = Some(seen);
        }
        open.held.save(progress).await?;
    }
    Ok(())
}

fn seen(book: &Book, mut text: Text) -> Seen {
    let found = text.found(book);
    match &found {
        Found::One(one) => {
            let page = one.page().get();
            Seen {
                page: Some(page),
                matched: text.number(&found, page),
                several: false,
            }
        }
        Found::Several(_) => Seen {
            several: true,
            ..Seen::default()
        },
        Found::NoneFits => Seen::default(),
    }
}
