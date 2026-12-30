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

/// The page and the question that an address names.
type Asked = (Option<u32>, Option<QuestionId>);

/// A book as one long scroll of its pages, opened at `page`, or where it was
/// left when none is named.
#[component]
pub(crate) fn PageScreen(
    book: BookId,
    #[props(!optional)] page: Option<u32>,
    #[props(!optional)] question: Option<QuestionId>,
) -> Element {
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
    #[props(!optional)] page: Option<u32>,
    #[props(!optional)] question: Option<QuestionId>,
    title: String,
    labels: Rc<[Option<String>]>,
    column: Column,
) -> Element {
    let reader = use_reader(book, column);
    use_loader(reader);
    use_address(reader);
    let look = use_follow(reader);
    let go = use_goto(reader, look);
    let mut asked = use_signal(|| None::<Asked>);
    let mut ready = use_signal(|| false);
    if ready() && *asked.peek() != Some((page, question)) {
        let first = asked.peek().is_none();
        asked.set(Some((page, question)));
        let elsewhere = page.is_some_and(|page| page != *reader.at.peek());
        if first || question.is_some() || elsewhere {
            go.call((page, question));
        }
    }
    rsx! {
        div { class: "unseen", Heading { text: title.clone() } }
        ReaderBar {
            labels: Rc::clone(&labels),
            jump: move |page| go.call((Some(page), None)),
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
fn use_goto(reader: Reader, look: Callback<()>) -> Callback<Asked> {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut opened = use_signal(|| false);
    use_callback(move |(page, question): Asked| {
        let column = reader.column.peek().clone();
        let first = !*opened.peek() && question.is_none();
        opened.set(true);
        let spot = match page {
            Some(page) if !first => Position { page, down: 0.0 },
            _ => opening(page, left(reader.book), column.count()),
        };
        if let Some(sight) = Sight::now() {
            sight.show(&column, spot, sight.line());
        }
        look.call(());
        if let (Some(page), Some(question)) = (page, question) {
            let backend = Rc::clone(&backend);
            spawn(seek(backend, reader, page, question));
        }
    })
}
