use std::rc::Rc;

use contract::{BookId, QuestionId, Rect};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::reading::column::Position;
use crate::screens::page::reader::Reader;
use crate::screens::page::sight::Sight;

/// Marks the passage of a question and brings it into the upper third of the
/// window, unless another page is read by then. `page` is where the address says
/// it starts.
pub(crate) async fn seek(
    backend: Rc<dyn Backend>,
    mut reader: Reader,
    page: u32,
    question: QuestionId,
) {
    let places = passage(&*backend, reader.book, question).await;
    let first = places
        .iter()
        .find(|(on, _)| *on == page)
        .map(|(_, place)| *place);
    reader.sought.set(places);
    if *reader.at.peek() != page {
        return;
    }
    if let (Some(place), Some(sight)) = (first, Sight::now()) {
        let spot = Position {
            page,
            down: place.top(),
        };
        sight.show(&reader.column.peek(), spot, sight.height / 3.0 - 1.0);
    }
}

async fn passage(backend: &dyn Backend, book: BookId, question: QuestionId) -> Vec<(u32, Rect)> {
    let asked = backend.questions(book).await;
    let cards = asked.map(|asked| asked.cards).unwrap_or_default();
    let card = cards.into_iter().find(|card| card.id == question);
    let quotes = card.map(|card| card.quotes).unwrap_or_default();
    let boxes = quotes.into_iter().flat_map(|quote| {
        let page = quote.page.get();
        quote.boxes.into_iter().map(move |place| (page, place))
    });
    boxes.collect()
}
