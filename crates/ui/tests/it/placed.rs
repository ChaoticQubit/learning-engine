use contract::{
    CharRange, Content, Origin, PageIndex, QuestionCard, QuestionId, QuestionState, Quote,
    TypedContent,
};
use ui::{Outline, placed};

use crate::shelf_of::{at, section};

fn card(name: u8, page: Option<u32>, state: QuestionState) -> QuestionCard {
    let quote = page.map(|page| Quote {
        page: PageIndex::new(page),
        range: CharRange::new(0, 1).expect("a range"),
        text: "a".to_owned(),
        boxes: Vec::new(),
    });
    QuestionCard {
        id: QuestionId::from_uuid(uuid::Uuid::from_bytes([name; 16])),
        book: None,
        content: Content::Typed(TypedContent {
            prompt: format!("Q{name}"),
            accepted: vec!["a".to_owned()],
            wrong: Vec::new(),
        }),
        quotes: quote.into_iter().collect(),
        origin: Origin::Book,
        state,
    }
}

#[test]
fn a_question_stands_under_the_deepest_section_that_holds_its_place() {
    let mut chapter = section(0, 0, 2);
    chapter.end = Some(at(40));
    let mut below = section(1, 1, 1);
    below.start = at(20);
    below.end = Some(at(40));
    let mut next = section(2, 0, 0);
    next.start = at(40);
    let outline = Outline::new(vec![chapter, below, next]);
    let cards = [
        card(1, Some(25), QuestionState::Active),
        card(2, Some(5), QuestionState::Suspended),
        card(3, Some(40), QuestionState::Active),
        card(4, Some(25), QuestionState::Rejected),
        card(5, Some(25), QuestionState::Draft),
        card(6, None, QuestionState::Active),
    ];

    let placed = placed(&outline, &cards);

    let names = |at: usize| {
        let rows = placed.under(Some(at));
        rows.iter().map(|row| row.text.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(names(0), ["Q2"]);
    assert_eq!(names(1), ["Q1"]);
    assert_eq!(names(2), ["Q3"]);
    assert_eq!(
        placed.under(None).len(),
        4,
        "a question without a place too"
    );
}
