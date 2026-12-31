use contract::{
    CharRange, Content, MarkQuestionsState as Writing, MarkState, Origin, PageIndex, QuestionCard,
    QuestionId, QuestionState, Quote, TypedContent,
};
use ui::{from_marks, writing_title, written_so_far};
use uuid::Uuid;

use crate::marks::{book, mark, writing};

fn card(id: u128, page: u32, state: QuestionState) -> QuestionCard {
    let content = r#"{"prompt":"?","accepted":["a"],"wrong":[]}"#;
    let content: TypedContent = serde_json::from_str(content).expect("content");
    QuestionCard {
        id: QuestionId::from_uuid(Uuid::from_u128(id)),
        book: Some(book()),
        content: Content::Typed(content),
        quotes: vec![Quote {
            text: "a".to_owned(),
            page: PageIndex::new(page),
            range: CharRange::new(0, 1).expect("a range"),
            boxes: Vec::new(),
        }],
        origin: Origin::Book,
        state,
    }
}

#[test]
fn the_questions_shown_are_those_on_pages_of_kept_marks() {
    let mut kept = mark(1);
    kept.state = MarkState::Kept;
    let mut waiting = mark(2);
    waiting.page = PageIndex::new(5);
    let cards = [
        card(1, 3, QuestionState::Active),
        card(2, 5, QuestionState::Active),
        card(3, 3, QuestionState::Rejected),
        card(4, 8, QuestionState::Active),
    ];
    let found = from_marks(&cards, &[kept, waiting]);
    assert_eq!(found, [cards[0].clone()]);
}

#[test]
fn the_title_says_where_the_writing_is() {
    let title = |state| writing_title(&writing(state));
    assert_eq!(title(Writing::Waiting), "Waiting to write");
    assert_eq!(title(Writing::Writing), "Writing questions for 2 marks");
    assert_eq!(title(Writing::Stopped), "Stopped");
    assert_eq!(title(Writing::Failed), "The questions could not be written");
    assert_eq!(title(Writing::Done), "No question came of your marks");
    let mut done = writing(Writing::Done);
    done.questions = 1;
    assert_eq!(writing_title(&done), "1 question from your marks");
}

#[test]
fn nothing_is_counted_before_there_is_something_to_count() {
    let mut asked = writing(Writing::Writing);
    assert_eq!(written_so_far(&asked), None);
    asked.marks_done = 1;
    assert_eq!(written_so_far(&asked), Some("1 of 2 marks done".to_owned()));
    (asked.marks_done, asked.questions) = (2, 3);
    let said = Some("2 of 2 marks done, 3 questions".to_owned());
    assert_eq!(written_so_far(&asked), said);
}
