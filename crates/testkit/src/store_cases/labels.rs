use std::sync::Arc;

use contract::{BookId, Scope};
use gateway_store::{Book, Store, StoreError};

use super::case::{Case, Outcome, cases, equal, mine, other, refused};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_new_book_has_no_labels_and_nobody_looked,
        labels_are_kept_in_page_order,
        a_book_without_labels_is_looked_at_once,
        labels_set_again_change_nothing,
        unlabelled_books_of_every_learner_are_listed,
        another_learners_labels_are_unknown,
    ]
}

const PRINTED: [Option<&str>; 2] = [Some("ii"), None];

fn owned(labels: &[Option<&str>]) -> Vec<Option<String>> {
    labels
        .iter()
        .map(|label| label.map(str::to_owned))
        .collect()
}

async fn shelved(store: &dyn Store, scope: &Scope, number: u64) -> Result<Book, StoreError> {
    let book = samples::book(number);
    let pages = [samples::page(0, "one"), samples::page(1, "two")];
    store.add_book(scope, &book, &pages, &[]).await?;
    Ok(book)
}

/// The waiting books of the two learners of these cases, as the list has
/// those of everyone.
async fn unlabelled(store: &dyn Store) -> Result<Vec<(Scope, BookId)>, StoreError> {
    let waiting = store.unfilled().await?.into_iter();
    let lacking = waiting.filter(|waiting| waiting.labels);
    let mut found: Vec<(Scope, BookId)> = lacking
        .map(|waiting| (waiting.scope, waiting.book))
        .collect();
    found.retain(|(scope, _)| [mine(), other()].contains(scope));
    found.sort_by_key(|(_, book)| *book);
    Ok(found)
}

async fn a_new_book_has_no_labels_and_nobody_looked(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store, &mine(), 1).await?;
    let labels = store.labels(&mine(), book.id).await?;
    equal(labels, vec![None, None], "labels")?;
    equal(unlabelled(&*store).await?, vec![(mine(), book.id)], "books")
}

/// Book 1 of my learner with the labels of its two pages kept.
async fn labelled(store: &dyn Store) -> Result<Book, StoreError> {
    let book = shelved(store, &mine(), 1).await?;
    store.set_labels(&mine(), book.id, &owned(&PRINTED)).await?;
    Ok(book)
}

async fn labels_are_kept_in_page_order(store: Arc<dyn Store>) -> Outcome {
    let book = labelled(&*store).await?;
    let labels = store.labels(&mine(), book.id).await?;
    equal(labels, owned(&PRINTED), "labels")?;
    equal(unlabelled(&*store).await?, Vec::new(), "books")
}

async fn a_book_without_labels_is_looked_at_once(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store, &mine(), 1).await?;
    store.set_labels(&mine(), book.id, &[None, None]).await?;
    equal(unlabelled(&*store).await?, Vec::new(), "books")
}

async fn labels_set_again_change_nothing(store: Arc<dyn Store>) -> Outcome {
    let book = labelled(&*store).await?;
    store.set_labels(&mine(), book.id, &owned(&PRINTED)).await?;
    let pages = [samples::page(0, "one"), samples::page(1, "two")];
    store.add_book(&mine(), &book, &pages, &[]).await?;
    let labels = store.labels(&mine(), book.id).await?;
    equal(labels, owned(&PRINTED), "labels")
}

async fn unlabelled_books_of_every_learner_are_listed(store: Arc<dyn Store>) -> Outcome {
    let first = shelved(&*store, &mine(), 1).await?;
    let second = shelved(&*store, &other(), 2).await?;
    let want = vec![(mine(), first.id), (other(), second.id)];
    equal(unlabelled(&*store).await?, want, "books")
}

async fn another_learners_labels_are_unknown(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store, &mine(), 1).await?;
    let read = store.labels(&other(), book.id).await;
    refused(read, &StoreError::NotFound, "their labels")?;
    let set = store.set_labels(&other(), book.id, &owned(&PRINTED)).await;
    refused(set, &StoreError::NotFound, "setting their labels")?;
    let labels = store.labels(&mine(), book.id).await?;
    equal(labels, vec![None, None], "my labels")
}
