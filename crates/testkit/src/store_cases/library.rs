use std::sync::Arc;

use contract::{BookId, PageIndex, Scope, Timestamp};
use gateway_store::{Book, ContentHash, NewJob, PageText, Store, StoreError};

use super::case::{Case, Outcome, at, cases, equal, mine, other, refused};
use super::jobs::other_contents;
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_book_and_its_pages_read_back,
        adding_the_same_book_again_changes_nothing,
        a_book_id_with_other_content_is_a_duplicate,
        the_same_page_twice_counts_once,
        two_texts_for_one_page_save_nothing,
        the_hash_of_another_book_is_a_duplicate,
        learners_may_hold_the_same_file,
        learners_of_two_tenants_are_apart,
        another_learners_book_id_cannot_be_used,
        another_learners_book_is_unknown,
        an_unknown_book_and_a_missing_page_are_not_found,
        books_are_listed_by_added_then_id,
        a_book_and_a_question_are_saved_with_their_jobs,
        a_write_that_changes_nothing_saves_no_jobs,
        a_refused_announce_saves_nothing,
    ]
}

fn pages() -> [PageText; 2] {
    [samples::page(0, "one"), samples::page(1, "two")]
}

async fn add(store: &dyn Store, scope: &Scope, book: &Book) -> Result<(), StoreError> {
    store.add_book(scope, book, &pages(), &[]).await
}

/// Saves book 1 and its pages for my learner.
async fn shelved(store: &dyn Store) -> Result<Book, StoreError> {
    let book = samples::book(1);
    add(store, &mine(), &book).await?;
    Ok(book)
}

async fn holds_the_pages(store: &dyn Store, scope: &Scope, book: BookId) -> Outcome {
    for page in pages() {
        let saved = store.page(scope, book, page.page).await?;
        equal(saved, page, "a page")?;
    }
    Ok(())
}

async fn holds_no_book(store: &dyn Store, scope: &Scope) -> Outcome {
    equal(store.books(scope).await?, Vec::new(), "books")?;
    equal(store.jobs(scope).await?, Vec::new(), "jobs")
}

async fn a_book_and_its_pages_read_back(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    equal(store.books(&mine()).await?, vec![book.clone()], "books")?;
    equal(
        store.book(&mine(), book.id).await?,
        Some(book.clone()),
        "book",
    )?;
    holds_the_pages(&*store, &mine(), book.id).await
}

async fn adding_the_same_book_again_changes_nothing(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let [first, second] = pages();
    store
        .add_book(&mine(), &book, &[second, first], &[])
        .await?;
    only_shelved(&*store, &book).await
}

/// Checks that my only book is this one, with its pages.
async fn only_shelved(store: &dyn Store, book: &Book) -> Outcome {
    equal(store.books(&mine()).await?, vec![book.clone()], "books")?;
    holds_the_pages(store, &mine(), book.id).await
}

fn changed_books(book: &Book) -> Vec<(Book, Vec<PageText>)> {
    let renamed = Book {
        title: "another".to_owned(),
        ..book.clone()
    };
    let rehashed = Book {
        hash: ContentHash::from_bytes([7; 32]),
        ..book.clone()
    };
    let later = Book {
        added: Timestamp::from_millis(99),
        ..book.clone()
    };
    let [first, second] = pages();
    let more = vec![first.clone(), second.clone(), samples::page(2, "new")];
    let reworded = vec![first.clone(), samples::page(1, "other")];
    vec![
        (renamed, pages().to_vec()),
        (rehashed, pages().to_vec()),
        (later, pages().to_vec()),
        (book.clone(), more),
        (book.clone(), reworded),
        (book.clone(), vec![first]),
    ]
}

async fn a_book_id_with_other_content_is_a_duplicate(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    for (changed, pages) in changed_books(&book) {
        let answer = store.add_book(&mine(), &changed, &pages, &[]).await;
        refused(answer, &StoreError::Duplicate, "other content")?;
        only_shelved(&*store, &book).await?;
        let added = store.page(&mine(), book.id, PageIndex::new(2)).await;
        refused(added, &StoreError::NotFound, "a page of a refused call")?;
    }
    Ok(())
}

async fn the_same_page_twice_counts_once(store: Arc<dyn Store>) -> Outcome {
    let book = samples::book(1);
    let [first, second] = pages();
    let twice = [first.clone(), second.clone(), first];
    store.add_book(&mine(), &book, &twice, &[]).await?;
    add(&*store, &mine(), &book).await?;
    holds_the_pages(&*store, &mine(), book.id).await
}

async fn two_texts_for_one_page_save_nothing(store: Arc<dyn Store>) -> Outcome {
    let book = samples::book(1);
    let [first, second] = pages();
    let torn = [first, second, samples::page(0, "other")];
    let answer = store
        .add_book(&mine(), &book, &torn, &[samples::job(1)])
        .await;
    refused(answer, &StoreError::Duplicate, "two texts")?;
    holds_no_book(&*store, &mine()).await
}

async fn the_hash_of_another_book_is_a_duplicate(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let copy = Book {
        hash: book.hash,
        ..samples::book(2)
    };
    let answer = store
        .add_book(&mine(), &copy, &pages(), &[samples::job(1)])
        .await;
    refused(answer, &StoreError::Duplicate, "the same file")?;
    equal(store.books(&mine()).await?, vec![book], "books")?;
    equal(store.jobs(&mine()).await?, Vec::new(), "jobs")
}

async fn learners_may_hold_the_same_file(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let theirs = Book {
        hash: book.hash,
        ..samples::book(2)
    };
    add(&*store, &other(), &theirs).await?;
    equal(store.books(&mine()).await?, vec![book], "my books")?;
    equal(store.books(&other()).await?, vec![theirs], "their books")
}

async fn learners_of_two_tenants_are_apart(store: Arc<dyn Store>) -> Outcome {
    let elsewhere = Scope {
        tenant: samples::id(2),
        ..mine()
    };
    shelved(&*store).await?;
    let books = store.books(&elsewhere).await?;
    equal(books, Vec::new(), "books in another tenant")
}

async fn another_learners_book_id_cannot_be_used(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let answer = store
        .add_book(&other(), &book, &pages(), &[samples::job(1)])
        .await;
    refused(answer, &StoreError::Duplicate, "their id")?;
    holds_no_book(&*store, &other()).await?;
    equal(store.books(&mine()).await?, vec![book], "my books")
}

async fn another_learners_book_is_unknown(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    equal(store.books(&other()).await?, Vec::new(), "their books")?;
    equal(store.book(&other(), book.id).await?, None, "their book")?;
    let page = store.page(&other(), book.id, PageIndex::new(0)).await;
    refused(page, &StoreError::NotFound, "their page")
}

async fn an_unknown_book_and_a_missing_page_are_not_found(store: Arc<dyn Store>) -> Outcome {
    let book = samples::book(1);
    let unknown = samples::book(2).id;
    equal(store.book(&mine(), unknown).await?, None, "book")?;
    let page = store.page(&mine(), unknown, PageIndex::new(0)).await;
    refused(page, &StoreError::NotFound, "a page of no book")?;
    add(&*store, &mine(), &book).await?;
    let page = store.page(&mine(), book.id, PageIndex::new(9)).await;
    refused(page, &StoreError::NotFound, "a missing page")
}

async fn books_are_listed_by_added_then_id(store: Arc<dyn Store>) -> Outcome {
    let dated = |number, added| Book {
        added: at(added),
        ..samples::book(number)
    };
    let (early, low, high) = (dated(3, 1), dated(1, 2), dated(2, 2));
    for book in [&high, &early, &low] {
        add(&*store, &mine(), book).await?;
    }
    equal(store.books(&mine()).await?, vec![early, low, high], "order")
}

async fn announced_keys(store: &dyn Store) -> Result<Vec<String>, StoreError> {
    let jobs = store.jobs(&mine()).await?;
    Ok(jobs.into_iter().map(|job| job.key).collect())
}

async fn a_book_and_a_question_are_saved_with_their_jobs(store: Arc<dyn Store>) -> Outcome {
    let (first, second) = (samples::job(1), samples::job(2));
    store
        .add_book(&mine(), &samples::book(1), &pages(), &[first])
        .await?;
    let questions = [samples::question(1)];
    store.add_questions(&mine(), &questions, &[second]).await?;
    let keys = announced_keys(&*store).await?;
    equal(keys, vec!["key 1".to_owned(), "key 2".to_owned()], "jobs")
}

async fn a_write_that_changes_nothing_saves_no_jobs(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let questions = [samples::question(1)];
    store.add_questions(&mine(), &questions, &[]).await?;
    let [torn, _] = other_contents(&samples::job(1));
    let late: [NewJob; 2] = [samples::job(1), torn];
    store.add_book(&mine(), &book, &pages(), &late).await?;
    store.add_questions(&mine(), &questions, &late).await?;
    equal(store.jobs(&mine()).await?, Vec::new(), "jobs")
}

async fn a_refused_announce_saves_nothing(store: Arc<dyn Store>) -> Outcome {
    let [torn, _] = other_contents(&samples::job(2));
    let announce = [samples::job(1), samples::job(2), torn];
    let book = samples::book(1);
    let added = store.add_book(&mine(), &book, &pages(), &announce).await;
    refused(added, &StoreError::Duplicate, "add_book")?;
    holds_no_book(&*store, &mine()).await?;
    let questions = [samples::question(1)];
    let added = store.add_questions(&mine(), &questions, &announce).await;
    refused(added, &StoreError::Duplicate, "add_questions")?;
    let saved = store.question(&mine(), questions[0].id).await?;
    equal(saved, None, "question")?;
    equal(store.jobs(&mine()).await?, Vec::new(), "jobs")
}
