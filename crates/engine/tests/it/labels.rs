use std::sync::Arc;

use contract::{Code, PageIndex};
use engine::{Engine, Parts};
use gateway_store::{Book, FileStore, LibraryStore, PageText};
use pdf_local::LocalPdf;
use testkit::MemoryStore;
use testkit::samples::{self, scope};

use crate::Hands;

/// Two roman pages, then the pages the book numbers from 1.
const ROMAN_FIRST: &str = "0 << /S /r >> 2 << /S /D >>";
const LINES: [&str; 4] = ["Cover", "Preface", "Water boils", "Ice melts"];

fn printed() -> Vec<Option<String>> {
    ["i", "ii", "1", "2"]
        .map(|label| Some(label.to_owned()))
        .to_vec()
}

fn engine(store: &Arc<MemoryStore>) -> Engine {
    Engine::new(Parts {
        store: store.clone(),
        pdf: Arc::new(LocalPdf),
        clock: Arc::new(Hands::default()),
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn an_added_book_tells_the_number_printed_on_each_page() {
    let books = engine(&Arc::default()).books();
    let pdf = testkit::pdf::numbered(&LINES, ROMAN_FIRST);

    let added = books.add(&scope(1), "Roman".to_owned(), pdf.into()).await;
    let book = added.expect("added").book.id;

    assert_eq!(books.labels(&scope(1), book).await.unwrap(), printed());
    let page = books
        .page(&scope(1), book, PageIndex::new(3))
        .await
        .unwrap();
    assert_eq!(page.text, "Ice melts");
    let theirs = books.labels(&scope(2), book).await.expect_err("unknown");
    assert_eq!(theirs.code, Code::NotFound);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_book_saved_without_labels_gets_them_from_its_kept_file() {
    let store = Arc::new(MemoryStore::default());
    let pdf: Arc<[u8]> = testkit::pdf::numbered(&LINES, ROMAN_FIRST).into();
    let book: Book = samples::book(1);
    let pages = [0, 1, 2, 3].map(|at| PageText {
        page: PageIndex::new(at),
        text: String::new(),
    });
    store.put_file(&scope(1), &book.hash, pdf).await.unwrap();
    store.add_book(&scope(1), &book, &pages, &[]).await.unwrap();
    let books = engine(&store).books();

    let failed = books.label_old_books().await.expect("labelled");

    assert!(failed.is_empty(), "{failed:?}");
    assert_eq!(books.labels(&scope(1), book.id).await.unwrap(), printed());
}
