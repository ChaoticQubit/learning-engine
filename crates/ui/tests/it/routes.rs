use contract::{BookId, CaptureId, HighlightId, PageIndex, QuestionId};
use uuid::Uuid;

const ID: &str = "00000000-0000-0000-0000-000000000007";

fn book() -> BookId {
    BookId::from_uuid(Uuid::from_u128(7))
}

fn question() -> QuestionId {
    QuestionId::from_uuid(Uuid::from_u128(7))
}

#[test]
fn the_routes_of_books_and_pages() {
    let page = PageIndex::new(0);
    assert_eq!(ui::books(None), "/v1/books");
    assert_eq!(ui::book(book()), format!("/v1/books/{ID}"));
    assert_eq!(ui::labels(book()), format!("/v1/books/{ID}/labels"));
    assert_eq!(ui::sizes(book()), format!("/v1/books/{ID}/sizes"));
    let first = format!("/v1/books/{ID}/pages/0");
    assert_eq!(ui::page(book(), page), first);
    assert_eq!(
        ui::picture(book(), page, 900),
        format!("{first}/picture?side=900")
    );
    assert_eq!(ui::quote(book(), page), format!("{first}/quote"));
}

#[test]
fn the_routes_of_questions_and_study() {
    assert_eq!(ui::questions(book()), format!("/v1/books/{ID}/questions"));
    assert_eq!(ui::new_question(), "/v1/questions");
    assert_eq!(ui::accept(question()), format!("/v1/questions/{ID}/accept"));
    assert_eq!(ui::reject(question()), format!("/v1/questions/{ID}/reject"));
    assert_eq!(
        ui::restore(question()),
        format!("/v1/questions/{ID}/restore")
    );
    assert_eq!(
        ui::replace(question()),
        format!("/v1/questions/{ID}/replace")
    );
    assert_eq!(ui::study_cards(20), "/v1/study/cards?limit=20");
    assert_eq!(ui::answers(), "/v1/study/answers");
    assert_eq!(ui::judgements(), "/v1/study/judgements");
    let answer = contract::AnswerId::from_uuid(Uuid::from_u128(7));
    let ruling = format!("/v1/study/answers/{ID}/judge");
    assert_eq!(ui::answer_ruling(answer), ruling);
}

#[test]
fn the_route_of_the_score_of_a_book() {
    assert_eq!(ui::score(book()), format!("/v1/books/{ID}/score"));
}

#[test]
fn the_routes_of_proposals() {
    assert_eq!(ui::model(), "/v1/model");
    assert_eq!(ui::drafts(book()), format!("/v1/books/{ID}/drafts"));
}

#[test]
fn a_title_cannot_change_the_address() {
    let title = "A&B=C? #1 +50% / \u{e9}.pdf~_-";
    assert_eq!(
        ui::books(Some(title)),
        "/v1/books?title=A%26B%3DC%3F%20%231%20%2B50%25%20%2F%20%C3%A9.pdf~_-"
    );
}

#[test]
fn the_routes_of_the_tree_and_of_a_round() {
    assert_eq!(ui::sections(book()), format!("/v1/books/{ID}/sections"));
    assert_eq!(ui::rounds(), "/v1/study/rounds");
}

#[test]
fn the_routes_of_videos_and_marks() {
    let video = CaptureId::from_uuid(Uuid::from_u128(7));
    assert_eq!(ui::videos_state(), "/v1/videos/state");
    assert_eq!(ui::videos(book()), format!("/v1/books/{ID}/videos"));
    assert_eq!(ui::video(video), format!("/v1/videos/{ID}"));
    assert_eq!(ui::stop_video(video), format!("/v1/videos/{ID}/stop"));
    assert_eq!(ui::resume_video(video), format!("/v1/videos/{ID}/resume"));
    assert_eq!(ui::book_marks(book()), format!("/v1/books/{ID}/marks"));
    let asked = format!("/v1/books/{ID}/marks/questions");
    assert_eq!(ui::mark_questions(book()), asked);
    let mark = HighlightId::from_uuid(Uuid::from_u128(7));
    assert_eq!(ui::video_pages(video), format!("/v1/videos/{ID}/pages"));
    assert_eq!(ui::keep_mark(mark), format!("/v1/marks/{ID}/keep"));
    assert_eq!(ui::remove_mark(mark), format!("/v1/marks/{ID}/remove"));
    let stop = ui::stop_mark_questions(book());
    assert_eq!(stop, format!("{asked}/stop"));
}
