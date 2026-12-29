use std::sync::Arc;

use contract::{PageIndex, Place, SectionRole};
use gateway_store::{Book, Store, StoreError, StoredSection, Unfilled};

use super::case::{Case, Outcome, cases, equal, mine, other, refused};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_new_book_has_no_sections,
        sections_are_kept_in_their_order_and_replaced,
        another_learners_sections_are_unknown,
        a_book_is_looked_at_once_for_all_it_lacks,
    ]
}

fn section(title: &str, level: u8, page: u32) -> StoredSection {
    StoredSection {
        title: title.to_owned(),
        level,
        role: SectionRole::BackMatter,
        start: Place {
            page: PageIndex::new(page),
            character: page + 3,
        },
    }
}

async fn shelved(store: &dyn Store) -> Result<Book, StoreError> {
    let book = samples::book(1);
    let pages = [samples::page(0, "one")];
    store.add_book(&mine(), &book, &pages, &[]).await?;
    Ok(book)
}

async fn a_new_book_has_no_sections(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    equal(store.sections(&mine(), book.id).await?, Vec::new(), "them")
}

async fn sections_are_kept_in_their_order_and_replaced(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let first = [section("b", 0, 7), section("a", 1, 2), section("a", 1, 2)];
    store.set_sections(&mine(), book.id, &first).await?;
    let kept = store.sections(&mine(), book.id).await?;
    equal(kept, first.to_vec(), "as given")?;
    let second = [section("c", 0, 1)];
    store.set_sections(&mine(), book.id, &second).await?;
    let kept = store.sections(&mine(), book.id).await?;
    equal(kept, second.to_vec(), "replaced")
}

async fn another_learners_sections_are_unknown(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let mine_kept = [section("a", 0, 0)];
    store.set_sections(&mine(), book.id, &mine_kept).await?;
    let read = store.sections(&other(), book.id).await;
    refused(read, &StoreError::NotFound, "their sections")?;
    let set = store.set_sections(&other(), book.id, &[]).await;
    refused(set, &StoreError::NotFound, "setting their sections")?;
    let kept = store.sections(&mine(), book.id).await?;
    equal(kept, mine_kept.to_vec(), "mine")
}

/// What the store says the one book of my learner lacks. The list has the
/// books of everyone.
async fn lacking(store: &dyn Store) -> Result<Vec<Unfilled>, StoreError> {
    let mut found = store.unfilled().await?;
    found.retain(|waiting| waiting.scope == mine());
    Ok(found)
}

async fn a_book_is_looked_at_once_for_all_it_lacks(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store).await?;
    let all = Unfilled {
        scope: mine(),
        book: book.id,
        labels: true,
        sections: true,
    };
    equal(lacking(&*store).await?, vec![all], "a new book")?;
    store.set_labels(&mine(), book.id, &[None]).await?;
    let sections = Unfilled {
        labels: false,
        ..all
    };
    equal(lacking(&*store).await?, vec![sections], "with labels")?;
    store.set_sections(&mine(), book.id, &[]).await?;
    equal(lacking(&*store).await?, Vec::new(), "with both")
}
