mod words;

use contract::{Label, PieceId, Topic};
use gateway_search::{
    Batch, MOST_HITS, MOST_KINDS, MOST_PIECES, MOST_QUERY, MOST_TEXT, MOST_TOPICS, Piece, Query,
    SearchError, SearchIndex, Sought,
};
use registry::Registry;
use uuid::Uuid;

fn label(name: &str) -> Label {
    Label::new(name).expect("a label")
}

fn topics(count: usize) -> Vec<Topic> {
    let topic = Topic {
        kind: label("book"),
        id: Uuid::from_u128(1),
    };
    vec![topic; count]
}

fn piece(text: usize, about: usize) -> Piece {
    Piece {
        id: PieceId::from_uuid(Uuid::from_u128(1)),
        kind: label("note"),
        topics: topics(about),
        language: None,
        text: "é".repeat(text),
    }
}

#[test]
fn a_batch_holds_its_limits() {
    let full = Batch::new(vec![piece(MOST_TEXT, MOST_TOPICS); 2]).expect("within");
    assert_eq!(full.pieces().len(), 2);
    let refused = |pieces| Batch::new(pieces).expect_err("over");
    let many = vec![piece(1, 0); MOST_PIECES + 1];
    assert_eq!(refused(many), SearchError::TooManyPieces);
    let long = vec![piece(1, 0), piece(MOST_TEXT + 1, 0)];
    assert_eq!(refused(long), SearchError::TextTooLong);
    let about = vec![piece(1, MOST_TOPICS + 1)];
    assert_eq!(refused(about), SearchError::TooManyTopics);
}

fn sought(text: usize, kinds: usize, about: usize, most: usize) -> Sought {
    Sought {
        text: "é".repeat(text),
        kinds: vec![label("note"); kinds],
        topics: topics(about),
        most,
    }
}

#[test]
fn a_query_holds_its_limits() {
    let full = sought(MOST_QUERY, MOST_KINDS, MOST_TOPICS, MOST_HITS);
    assert!(Query::new(full).is_ok());
    assert!(Query::new(sought(0, 0, 0, 1)).is_ok());
    let cases = [
        (sought(MOST_QUERY + 1, 0, 0, 1), SearchError::QueryTooLong),
        (sought(1, MOST_KINDS + 1, 0, 1), SearchError::TooManyKinds),
        (sought(1, 0, MOST_TOPICS + 1, 1), SearchError::TooManyTopics),
        (sought(1, 0, 0, 0), SearchError::HitCount),
        (sought(1, 0, 0, MOST_HITS + 1), SearchError::HitCount),
    ];
    for (sought, refusal) in cases {
        assert_eq!(Query::new(sought), Err(refusal));
    }
}

#[test]
fn engines_are_chosen_like_every_option() {
    fn shared<T: Send + Sync + ?Sized>() {}
    shared::<dyn SearchIndex>();
    let engines: Registry<dyn SearchIndex> = Registry::new();
    assert!(engines.current().is_err());
}
