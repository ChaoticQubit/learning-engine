use std::sync::Arc;

use contract::Scope;
use gateway_store::{ContentHash, Store, StoreError};

use super::case::{Case, Outcome, cases, equal, mine, other, refused};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_file_comes_back_byte_for_byte,
        an_empty_file_comes_back,
        a_file_of_five_megabytes_comes_back,
        a_repeated_file_changes_nothing,
        another_learners_file_is_not_found,
        an_unknown_file_is_not_found,
    ]
}

fn hash() -> ContentHash {
    samples::book(1).hash
}

/// Every byte value in turn, `length` bytes in all.
fn bytes(length: usize) -> Arc<[u8]> {
    (0..=u8::MAX).cycle().take(length).collect()
}

/// Checks that the file is these bytes, without printing them when not.
async fn holds(store: &dyn Store, scope: &Scope, want: &[u8]) -> Outcome {
    let got = store.file(scope, &hash()).await?;
    equal(got.len(), want.len(), "the length of the file")?;
    equal(
        *got == *want,
        true,
        "the bytes of the file are the saved ones",
    )
}

async fn round_trip(store: &dyn Store, bytes: Arc<[u8]>) -> Outcome {
    store.put_file(&mine(), &hash(), Arc::clone(&bytes)).await?;
    holds(store, &mine(), &bytes).await
}

async fn a_file_comes_back_byte_for_byte(store: Arc<dyn Store>) -> Outcome {
    round_trip(&*store, bytes(1000)).await
}

async fn an_empty_file_comes_back(store: Arc<dyn Store>) -> Outcome {
    round_trip(&*store, bytes(0)).await
}

async fn a_file_of_five_megabytes_comes_back(store: Arc<dyn Store>) -> Outcome {
    round_trip(&*store, bytes(5 * 1024 * 1024)).await
}

async fn a_repeated_file_changes_nothing(store: Arc<dyn Store>) -> Outcome {
    round_trip(&*store, bytes(3)).await?;
    store.put_file(&mine(), &hash(), bytes(3)).await?;
    store.put_file(&mine(), &hash(), bytes(4)).await?;
    holds(&*store, &mine(), &bytes(3)).await
}

async fn another_learners_file_is_not_found(store: Arc<dyn Store>) -> Outcome {
    round_trip(&*store, bytes(3)).await?;
    let read = store.file(&other(), &hash()).await;
    refused(read, &StoreError::NotFound, "their read")?;
    store.put_file(&other(), &hash(), bytes(4)).await?;
    holds(&*store, &other(), &bytes(4)).await?;
    holds(&*store, &mine(), &bytes(3)).await
}

async fn an_unknown_file_is_not_found(store: Arc<dyn Store>) -> Outcome {
    round_trip(&*store, bytes(3)).await?;
    let read = store.file(&mine(), &samples::book(2).hash).await;
    refused(read, &StoreError::NotFound, "another hash")
}
