use contract::{Scope, Topic};
use gateway_search::{Filled, Piece, SearchIndex, Source};

use crate::samples::{label, matching, me, piece, put, scope, topic};

fn source(kind: &str, book: u128) -> Source {
    Source {
        kind: label(kind),
        about: topic("book", book),
    }
}

fn filled(kind: &str, book: u128, version: u32) -> Filled {
    Filled {
        source: source(kind, book),
        version,
    }
}

async fn note(index: &dyn SearchIndex, scope: &Scope, note: Filled) {
    index.note_filled(scope, &note).await.expect("notes");
}

/// The notes of the learner in one order.
async fn notes(index: &dyn SearchIndex, scope: &Scope) -> Vec<Filled> {
    let mut notes = index.filled(scope).await.expect("lists");
    notes.sort_by_key(|note| {
        let about = &note.source.about;
        (note.source.kind.as_str().to_owned(), about.id, note.version)
    });
    notes
}

pub async fn a_note_of_a_filled_source_is_listed(index: &dyn SearchIndex) {
    assert_eq!(notes(index, &me()).await, []);
    note(index, &me(), filled("passage", 1, 1)).await;
    note(index, &me(), filled("question", 1, 1)).await;
    note(index, &me(), filled("passage", 2, 1)).await;
    note(index, &me(), filled("passage", 1, 2)).await;
    let expected = [
        filled("passage", 1, 2),
        filled("passage", 2, 1),
        filled("question", 1, 1),
    ];
    assert_eq!(notes(index, &me()).await, expected);
}

pub async fn notes_of_learners_never_mix(index: &dyn SearchIndex) {
    note(index, &me(), filled("passage", 1, 1)).await;
    for other in [scope(1, 2), scope(2, 1)] {
        assert_eq!(notes(index, &other).await, []);
        note(index, &other, filled("passage", 1, 7)).await;
    }
    assert_eq!(notes(index, &me()).await, [filled("passage", 1, 1)]);
}

fn about(number: u128, kind: &str, book: u128) -> Piece {
    Piece {
        kind: label(kind),
        topics: vec![topic("book", book)],
        ..piece(number, "cell")
    }
}

async fn two_books(index: &dyn SearchIndex) {
    let pieces = vec![
        about(1, "passage", 1),
        about(2, "question", 1),
        about(3, "passage", 2),
    ];
    put(index, &me(), pieces).await;
    let notes = [("passage", 1), ("question", 1), ("passage", 2)];
    for (kind, book) in notes {
        note(index, &me(), filled(kind, book, 1)).await;
    }
}

pub async fn a_removed_source_takes_its_pieces_and_note(index: &dyn SearchIndex) {
    two_books(index).await;
    let gone = source("passage", 1);
    index.remove_source(&me(), &gone).await.expect("removes");
    assert_eq!(matching(index, &me(), "cell").await, [2, 3]);
    let left = [filled("passage", 2, 1), filled("question", 1, 1)];
    assert_eq!(notes(index, &me()).await, left);
}

pub async fn a_removed_topic_or_learner_takes_the_notes(index: &dyn SearchIndex) {
    two_books(index).await;
    let other = scope(1, 2);
    note(index, &other, filled("passage", 1, 1)).await;
    let book: Topic = topic("book", 1);
    index.remove_topic(&me(), &book).await.expect("removes");
    assert_eq!(notes(index, &me()).await, [filled("passage", 2, 1)]);
    index.forget(&me()).await.expect("forgets");
    assert_eq!(notes(index, &me()).await, []);
    assert_eq!(notes(index, &other).await, [filled("passage", 1, 1)]);
}
