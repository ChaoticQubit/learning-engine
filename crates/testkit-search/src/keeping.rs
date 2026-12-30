use gateway_search::{SearchIndex, Sought};

use crate::samples::{NONE, found, id, matching, me, piece, put, scope, sought, topic};

pub async fn learners_and_tenants_never_mix(index: &dyn SearchIndex) {
    let others = [scope(1, 2), scope(2, 1)];
    let book = topic("book", 1);
    let mut mine = piece(1, "cell mine");
    mine.topics = vec![book.clone()];
    put(index, &me(), vec![mine]).await;
    for other in &others {
        assert_eq!(matching(index, other, "cell").await, NONE);
    }
    put(index, &others[0], vec![piece(1, "cell of a learner")]).await;
    put(index, &others[1], vec![piece(1, "cell of a tenant")]).await;
    assert_eq!(matching(index, &me(), "mine").await, [1]);
    for other in &others {
        index.remove_topic(other, &book).await.expect("removes");
        index.remove(other, id(1)).await.expect("removes");
        index.forget(other).await.expect("forgets");
    }
    assert_eq!(matching(index, &me(), "mine").await, [1]);
}

pub async fn the_same_id_is_there_once(index: &dyn SearchIndex) {
    put(index, &me(), vec![piece(1, "ribosome")]).await;
    let twice = vec![piece(1, "vacuole"), piece(1, "nucleus")];
    put(index, &me(), twice).await;
    assert_eq!(matching(index, &me(), "nucleus").await, [1]);
    assert_eq!(matching(index, &me(), "ribosome vacuole").await, NONE);
}

pub async fn what_is_removed_by_id_is_gone(index: &dyn SearchIndex) {
    let both = vec![piece(1, "cell wall"), piece(2, "cell core")];
    put(index, &me(), both).await;
    index.remove(&me(), id(1)).await.expect("removes");
    index.remove(&me(), id(9)).await.expect("an unknown id");
    assert_eq!(matching(index, &me(), "cell").await, [2]);
    assert_eq!(matching(index, &me(), "wall").await, NONE);
}

pub async fn what_is_removed_by_topic_is_gone(index: &dyn SearchIndex) {
    let about = |number, chapter| {
        let mut piece = piece(number, "cell");
        piece.topics = vec![topic("book", 1), topic("chapter", chapter)];
        piece
    };
    put(index, &me(), vec![about(1, 1), about(2, 2)]).await;
    let gone = topic("chapter", 1);
    index.remove_topic(&me(), &gone).await.expect("removes");
    assert_eq!(matching(index, &me(), "cell").await, [2]);
}

pub async fn a_forgotten_learner_is_gone(index: &dyn SearchIndex) {
    put(index, &me(), vec![piece(1, "cell"), piece(2, "cell")]).await;
    assert_eq!(matching(index, &me(), "cell").await, [1, 2]);
    index.forget(&me()).await.expect("forgets");
    assert_eq!(matching(index, &me(), "cell").await, NONE);
}

async fn answers(index: &dyn SearchIndex) -> Vec<Vec<u128>> {
    let mut answers = Vec::new();
    for text in ["cell", "cell wall", "green wall"] {
        let few = Sought {
            most: 3,
            ..sought(text)
        };
        answers.push(found(index, &me(), few).await);
    }
    answers
}

pub async fn building_again_gives_the_same(index: &dyn SearchIndex) {
    let texts = ["cell wall", "green wall", "cell core", "cell wall", "cell"];
    let pieces: Vec<_> = (1..).zip(texts).map(|(n, text)| piece(n, text)).collect();
    put(index, &me(), pieces.clone()).await;
    let first = answers(index).await;
    assert_eq!(first[0].len(), 3);
    assert_eq!(answers(index).await, first);
    index.forget(&me()).await.expect("forgets");
    for piece in pieces.into_iter().rev() {
        put(index, &me(), vec![piece]).await;
    }
    assert_eq!(answers(index).await, first);
}
