use gateway_store::{
    FilmedPage, LibraryStore, MarkStore, PageReading, QuestionState as Stored, StudyStore,
};
use testkit::run;
use testkit::samples::{self, id};

use super::{fresh, me, new, typed};

use contract::{Content, HighlightId, NewQuestion, PageIndex, TypedContent};

/// A book of 1 with one kept mark, and the questions about that book.
async fn marked() -> (
    std::sync::Arc<testkit::MemoryStore>,
    feature_questions::Questions,
    NewQuestion,
    HighlightId,
) {
    let (store, questions) = fresh();
    let book = samples::book(1);
    store
        .add_book(&me(), &book, &[], &[])
        .await
        .expect("a book");
    let video = samples::video(1, book.id);
    store.add_video(&me(), &video, &[]).await.expect("a video");
    let mark = samples::mark(1, &[(0, 4)]).expect("a mark");
    let reading = PageReading::Read {
        page: PageIndex::new(0),
        marks: vec![mark.clone()],
        few_frames: false,
    };
    let filmed = FilmedPage::new(0, reading).expect("a page");
    store
        .keep_page(&me(), video.id, &filmed)
        .await
        .expect("kept");
    let question = NewQuestion {
        book: book.id,
        ..new(1)
    };
    (store, questions, question, mark.id)
}

#[test]
fn the_questions_of_a_mark_are_saved_active_and_name_it() {
    run(async {
        let (store, questions, first, mark) = marked().await;
        let second = NewQuestion {
            id: id(2),
            content: typed("q"),
            ..first.clone()
        };
        let both = vec![first, second];
        questions
            .add_marked(&me(), mark, both)
            .await
            .expect("saved");
        let saved = store.questions(&me(), samples::book(1).id).await;
        let saved = saved.expect("listed");
        let named: Vec<_> = saved.iter().map(|one| (one.mark, one.state)).collect();
        assert_eq!(named, vec![(Some(mark), Stored::Active); 2]);
        let listed = questions.of_book(&me(), samples::book(1).id).await;
        let cards = listed.expect("listed").cards;
        let named: Vec<_> = cards.iter().map(|card| card.mark).collect();
        assert_eq!(named, [Some(mark); 2]);
    });
}

#[test]
fn one_bad_question_of_a_mark_saves_none_of_them() {
    run(async {
        let (store, questions, first, mark) = marked().await;
        let empty = Content::Typed(TypedContent {
            prompt: String::new(),
            accepted: Vec::new(),
            wrong: Vec::new(),
        });
        let second = NewQuestion {
            id: id(2),
            content: empty,
            ..first.clone()
        };
        let refused = questions.add_marked(&me(), mark, vec![first, second]).await;
        assert!(refused.is_err());
        let saved = store.questions(&me(), id(1)).await.unwrap_or_default();
        assert!(saved.is_empty());
    });
}
