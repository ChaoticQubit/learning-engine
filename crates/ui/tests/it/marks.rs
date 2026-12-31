use contract::{
    BookId, CaptureId, CharRange, HighlightId, Mark, MarkKind, MarkQuestions, MarkQuestionsState,
    MarkState, NewMark, PageIndex,
};
use uuid::Uuid;

pub(crate) fn book() -> BookId {
    BookId::from_bytes([7; 16])
}

/// A sure mark that waits, on page 3.
pub(crate) fn mark(id: u128) -> Mark {
    let range = CharRange::new(1, 4).expect("a range");
    Mark {
        video: Some(CaptureId::from_uuid(Uuid::from_u128(3))),
        book: book(),
        page: PageIndex::new(3),
        state: MarkState::Waiting,
        questions: 0,
        found: NewMark {
            id: HighlightId::from_uuid(Uuid::from_u128(id)),
            kind: MarkKind::Underline,
            ranges: vec![range].try_into().expect("ranges"),
            words: "abc".to_owned().try_into().expect("words"),
            sure: 0.9.try_into().expect("sure"),
        },
    }
}

pub(crate) fn writing(state: MarkQuestionsState) -> MarkQuestions {
    MarkQuestions {
        state,
        marks: 2,
        marks_done: 0,
        questions: 0,
        without: 0,
        failure: None,
    }
}
