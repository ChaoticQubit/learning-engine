use contract::{
    CharRange, ClozeContent, Content, Origin, PageIndex, QuestionCard, QuestionState, Quote,
    TypedContent,
};
use ui::{Row, new_id, rows};

fn card(content: Content, state: QuestionState, page: Option<u32>) -> QuestionCard {
    let quote = |page| Quote {
        text: "text".to_owned(),
        page: PageIndex::new(page),
        range: CharRange::new(0, 4).expect("a range"),
        boxes: Vec::new(),
    };
    QuestionCard {
        id: new_id(),
        book: None,
        content,
        quotes: page.map(quote).into_iter().collect(),
        origin: Origin::Book,
        state,
        mark: None,
    }
}

pub(crate) fn gap() -> Content {
    Content::Cloze(ClozeContent {
        before: "The ".to_owned(),
        after: " turns.".to_owned(),
        accepted: vec!["wheel".to_owned()],
        wrong: Vec::new(),
    })
}

fn asked() -> Content {
    Content::Typed(TypedContent {
        prompt: "Why?".to_owned(),
        accepted: vec!["so".to_owned()],
        wrong: Vec::new(),
    })
}

#[test]
fn rows_tell_page_kind_and_state_and_leave_rejected_ones_out() {
    let cards = [
        card(asked(), QuestionState::Rejected, Some(0)),
        card(gap(), QuestionState::Active, Some(4)),
        card(asked(), QuestionState::Suspended, None),
    ];
    let labels = ["i", "ii", "1", "2", "3"].map(|label| Some(label.to_owned()));
    let shown: Vec<Row> = rows(&cards, &[], &labels);

    assert_eq!(shown.len(), 2);
    assert_eq!(shown[0].card.id, cards[1].id);
    assert_eq!(shown[0].text, "The ____ turns.");
    assert_eq!(shown[0].details, "Page 3 · Blanked word · Asked");
    assert_eq!(shown[1].text, "Why?");
    assert_eq!(shown[1].details, "Written answer · Paused");
}

#[test]
fn a_removal_stays_listed_with_its_way_back_and_a_replaced_version_does_not() {
    let cards = [
        card(asked(), QuestionState::Rejected, None),
        card(gap(), QuestionState::Rejected, None),
        card(gap(), QuestionState::Active, None),
    ];
    let removed = [cards[0].id, cards[2].id];
    let shown = rows(&cards, &removed, &[]);

    let listed: Vec<_> = shown.iter().map(|row| (row.card.id, row.removed)).collect();
    assert_eq!(listed, [(cards[0].id, true), (cards[2].id, true)]);
}

#[test]
fn questions_come_in_the_order_of_their_pages() {
    let asked_on = |page| card(asked(), QuestionState::Active, page);
    let cards = [asked_on(Some(9)), asked_on(None), asked_on(Some(2))];
    let shown = rows(&cards, &[], &[]);

    let ids: Vec<_> = shown.iter().map(|row| row.card.id).collect();
    assert_eq!(ids, [cards[2].id, cards[0].id, cards[1].id]);
}
