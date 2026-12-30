use std::rc::Rc;

use contract::{BookId, QuestionId};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::reading::column::{Column, Position};
use crate::reading::kept::opening;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::page::address_bar::use_address;
use crate::screens::page::follow::use_follow;
use crate::screens::page::loader::use_loader;
use crate::screens::page::memory::left;
use crate::screens::page::pages::Pages;
use crate::screens::page::panel::Panel;
use crate::screens::page::reader::{Reader, use_reader};
use crate::screens::page::reader_bar::ReaderBar;
use crate::screens::page::sight::Sight;
use crate::screens::page::sought::seek;

/// A book as one long scroll of its pages, opened at `page`.
#[component]
pub(crate) fn PageScreen(book: BookId, page: u32, question: Option<QuestionId>) -> Element {
    let found = use_load("the book", move |backend| async move {
        let view = backend.book(book).await?;
        let labels: Rc<[Option<String>]> = backend.labels(book).await?.into();
        let sizes = backend.sizes(book).await?;
        let column = Column::new(&sizes, view.pages);
        Ok((view.book.title, labels, column))
    });
    match found {
        Ok(((title, labels, column), _)) => rsx! {
            Book { book, page, question, title, labels, column }
        },
        Err(shown) => shown,
    }
}

#[component]
fn Book(
    book: BookId,
    page: u32,
    question: Option<QuestionId>,
    title: String,
    labels: Rc<[Option<String>]>,
    column: Column,
) -> Element {
    let reader = use_reader(book, column);
    use_loader(reader);
    use_address(reader);
    let look = use_follow(reader);
    let go = use_goto(reader, look);
    let mut asked = use_signal(|| None::<(u32, Option<QuestionId>)>);
    let mut ready = use_signal(|| false);
    if ready() && *asked.peek() != Some((page, question)) {
        let first = asked.peek().is_none();
        asked.set(Some((page, question)));
        if first || question.is_some() || page != *reader.at.peek() {
            go.call((page, question));
        }
    }
    rsx! {
        div { class: "unseen", Heading { text: title.clone() } }
        ReaderBar {
            labels: Rc::clone(&labels),
            jump: move |page| go.call((page, None)),
        }
        div {
            class: "reading",
            onmounted: move |_| ready.set(true),
            Pages { labels, title }
            Panel {}
        }
    }
}

/// Scrolls to a page, or to the passage of a question on it. A book opened for
/// the first time goes on where it was left.
fn use_goto(reader: Reader, look: Callback<()>) -> Callback<(u32, Option<QuestionId>)> {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut opened = use_signal(|| false);
    use_callback(move |(page, question): (u32, Option<QuestionId>)| {
        let column = reader.column.peek().clone();
        let first = !*opened.peek() && question.is_none();
        opened.set(true);
        let spot = match first {
            true => opening(page, left(reader.book), column.count()),
            false => Position { page, down: 0.0 },
        };
        if let Some(sight) = Sight::now() {
            sight.show(&column, spot, sight.line());
        }
        look.call(());
        if let Some(question) = question {
            let backend = Rc::clone(&backend);
            spawn(seek(backend, reader, page, question));
        }
    })
}
