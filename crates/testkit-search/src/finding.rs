use gateway_search::{MOST_QUERY, SearchIndex, Sought, Why};

use crate::samples::{NONE, found, hits, label, matching, me, piece, put, sought, topic};

pub async fn a_hit_holds_a_searched_word(index: &dyn SearchIndex) {
    let pieces = vec![
        piece(1, "The mitochondria make energy."),
        piece(2, "Ribosomes make proteins."),
    ];
    put(index, &me(), pieces).await;
    assert_eq!(matching(index, &me(), "mitochondria").await, [1]);
    assert_eq!(matching(index, &me(), "proteins, please").await, [2]);
    assert_eq!(matching(index, &me(), "zebra").await, NONE);
}

pub async fn hits_are_ranked_from_one(index: &dyn SearchIndex) {
    put(index, &me(), vec![piece(1, "cell"), piece(2, "cell")]).await;
    let hits = hits(index, &me(), sought("cell")).await;
    let ranks: Vec<_> = hits.iter().map(|hit| (hit.rank, hit.why)).collect();
    assert_eq!(ranks, [(1, Why::Words), (2, Why::Words)]);
    let one = Sought {
        most: 1,
        ..sought("cell")
    };
    assert_eq!(
        found(index, &me(), one).await,
        [hits[0].id.uuid().as_u128()]
    );
}

pub async fn more_words_rank_higher(index: &dyn SearchIndex) {
    let pieces = vec![
        piece(1, "red gray dust stone"),
        piece(2, "gray dust wind sand"),
        piece(3, "red green dust stone"),
        piece(4, "red green blue stone"),
    ];
    put(index, &me(), pieces).await;
    let order = found(index, &me(), sought("red green blue")).await;
    assert_eq!(order, [4, 3, 1]);
}

pub async fn topics_and_kinds_narrow(index: &dyn SearchIndex) {
    let about = |number, kind, book, chapter| {
        let mut piece = piece(number, "cell");
        piece.kind = label(kind);
        piece.topics = vec![topic("book", book), topic("chapter", chapter)];
        piece
    };
    let pieces = vec![
        about(1, "note", 1, 1),
        about(2, "card", 1, 2),
        about(3, "note", 2, 3),
    ];
    put(index, &me(), pieces).await;
    let cases = [
        (vec!["note"], vec![], vec![1, 3]),
        (vec!["note", "card"], vec![], vec![1, 2, 3]),
        (vec!["question"], vec![], vec![]),
        (vec![], vec![topic("book", 1)], vec![1, 2]),
        (vec![], vec![topic("book", 1), topic("chapter", 2)], vec![2]),
        (
            vec![],
            vec![topic("chapter", 1), topic("chapter", 2)],
            vec![],
        ),
        (vec![], vec![topic("notebook", 1)], vec![]),
        (vec!["note"], vec![topic("book", 1)], vec![1]),
    ];
    for (kinds, topics, expected) in cases {
        let narrowed = Sought {
            kinds: kinds.into_iter().map(label).collect(),
            topics,
            ..sought("cell")
        };
        let mut numbers = found(index, &me(), narrowed).await;
        numbers.sort_unstable();
        assert_eq!(numbers, expected);
    }
}

pub async fn capitals_and_accents_do_not_matter(index: &dyn SearchIndex) {
    let pieces = vec![
        piece(1, "Caf\u{e9} M\u{fc}ller"),
        piece(2, "Cafe\u{301} noir"),
        piece(3, "THE CELL"),
        piece(4, "Ma\u{f1}ana \u{17d}ivot"),
    ];
    put(index, &me(), pieces).await;
    for text in ["cafe", "CAF\u{c9}", "cafe\u{301}"] {
        assert_eq!(matching(index, &me(), text).await, [1, 2], "{text}");
    }
    assert_eq!(matching(index, &me(), "muller").await, [1]);
    assert_eq!(matching(index, &me(), "Cell").await, [3]);
    for text in ["manana", "man\u{303}ana", "zivot"] {
        assert_eq!(matching(index, &me(), text).await, [4], "{text}");
    }
}

pub async fn other_writing_systems_are_found(index: &dyn SearchIndex) {
    let pieces = vec![
        piece(1, "সালোকসংশ্লেষণ প্রক্রিয়ায় উদ্ভিদ খাদ্য তৈরি করে।"),
        piece(2, "植物通过光合作用制造食物。"),
    ];
    put(index, &me(), pieces).await;
    for text in ["উদ্ভিদ", "খাদ্য।", "প্রক্রিয়ায়"]
    {
        assert_eq!(matching(index, &me(), text).await, [1], "{text}");
    }
    for text in ["光合", "食物", "光合作用", "什么是光合作用？"] {
        assert_eq!(matching(index, &me(), text).await, [2], "{text}");
    }
    for text in ["দ", "电脑", "合光"] {
        assert_eq!(matching(index, &me(), text).await, NONE, "{text}");
    }
}

pub async fn text_like_a_command_is_plain(index: &dyn SearchIndex) {
    put(index, &me(), vec![piece(1, "cells"), piece(2, "walls")]).await;
    let texts = [
        "\"cells",
        "cells\"\"",
        "cells AND nothing",
        "NOT cells",
        "cells OR",
        "NEAR(cells, 2)",
        "cells*",
        "^cells",
        "[cells]",
        "-cells",
        "text:cells",
        "cells\0) DROP TABLE piece; --",
        "'cells';",
    ];
    for text in texts {
        assert_eq!(matching(index, &me(), text).await, [1], "{text:?}");
    }
    assert_eq!(matching(index, &me(), "cel*").await, NONE);
}

pub async fn empty_and_long_searches_are_answered(index: &dyn SearchIndex) {
    put(index, &me(), vec![piece(1, "cell")]).await;
    for text in ["", "   ", "\"", "* - ( )", "。"] {
        assert_eq!(matching(index, &me(), text).await, NONE, "{text:?}");
    }
    let many: String = (0..).map(|n| format!("w{n} ")).take(150).collect();
    let longest = format!("cell {many}");
    let joined = "光合".repeat(MOST_QUERY / 2);
    assert!(longest.chars().count() <= MOST_QUERY);
    assert_eq!(matching(index, &me(), &longest).await, [1]);
    let unlike: String = ('\u{4e00}'..).take(MOST_QUERY).collect();
    let letters = ('\u{3b1}'..).filter(|c| c.is_alphabetic());
    let single: String = letters
        .take(MOST_QUERY / 2)
        .flat_map(|c| [c, ' '])
        .collect();
    for text in [joined, unlike, single] {
        assert_eq!(matching(index, &me(), &text).await, NONE);
    }
}

pub async fn a_hit_names_its_kind_and_topics(index: &dyn SearchIndex) {
    let mut one = piece(1, "cell");
    one.kind = label("passage");
    one.topics = vec![topic("book", 1), topic("chapter", 2), topic("page", 3)];
    let topics = one.topics.clone();
    put(index, &me(), vec![one]).await;
    let got = hits(index, &me(), sought("cell")).await;
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].kind, label("passage"));
    assert_eq!(got[0].topics, topics);
}
