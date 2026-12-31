use contract::{BookId, Mark, MarkState, PageIndex};
use gateway_store::unsaved;
use pinned::uuid;

use crate::filmed_page::one_character_mark;

#[test]
#[should_panic(expected = "a mark of another page")]
fn marks_of_another_page_are_never_compared() {
    let saved = Mark {
        video: None,
        book: BookId::from_uuid(uuid(pinned::A)),
        page: PageIndex::new(2),
        state: MarkState::Kept,
        questions: 0,
        found: one_character_mark(1),
    };
    unsaved(PageIndex::new(1), &[], &[saved]);
}
