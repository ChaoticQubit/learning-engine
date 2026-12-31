use contract::{
    CharRange, Content, MarkQuestionsState as Writing, MarkState, Origin, PageIndex, QuestionCard,
    QuestionId, QuestionState, Quote, TypedContent,
};
use ui::{from_marks, writing_title, written_so_far};
use uuid::Uuid;

use crate::marks::{book, mark, writing};

fn card(id: u128, named: Option<u128>, state: QuestionState) -> QuestionCard {
    let content = r#"{"prompt":"?","accepted":["a"],"wrong":[]}"#;
    let content: TypedContent = serde_json::from_str(content).expect("content");
    QuestionCard {
        id: QuestionId::from_uuid(Uuid::from_u128(id)),
        book: Some(book()),
        content: Content::Typed(content),
        quotes: vec![Quote {
            text: "a".to_owned(),
            page: PageIndex::new(3),
            range: CharRange::new(0, 1).expect("a range"),
            boxes: Vec::new(),
        }],
        origin: Origin::Book,
        state,
        mark: named.map(|number| mark(number).found.id),
    }
}

#[test]
fn the_questions_shown_are_those_that_name_a_kept_mark() {
    let mut kept = mark(1);
    kept.state = MarkState::Kept;
    let waiting = mark(2);
    let mut removed = mark(3);
    removed.state = MarkState::Removed;
    let cards = [
        card(1, Some(1), QuestionState::Active),
        card(2, Some(2), QuestionState::Active),
        card(3, Some(3), QuestionState::Active),
        card(4, Some(1), QuestionState::Suspended),
        card(5, None, QuestionState::Active),
        card(6, Some(4), QuestionState::Active),
    ];
    let found = from_marks(&cards, &[kept, waiting, removed]);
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
