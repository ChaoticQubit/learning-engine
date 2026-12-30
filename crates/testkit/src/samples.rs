use contract::{
    BookId, CharRange, EventKind, Grade, Id, MarkKind, MarkRanges, MarkWords, NewMark, Origin,
    PageIndex, QuestionId, Scope, Sureness, Timestamp,
};
use gateway_store::{
    Answer, Book, ContentHash, Grader, NewJob, PageText, Question, QuestionState, Video, Work,
};

/// The id that stands for `number`.
pub fn id<T>(number: u128) -> Id<T> {
    let digits = format!("{number:032x}");
    Id::from_uuid(digits.parse().unwrap_or_default())
}

/// One learner for each number, all of one tenant.
pub fn scope(learner: u128) -> Scope {
    Scope {
        tenant: id(1),
        learner: id(learner),
    }
}

/// A book added at `number` milliseconds, with a hash of its own.
pub fn book(number: u64) -> Book {
    let mut hash = [0; 32];
    hash[..8].copy_from_slice(&number.to_be_bytes());
    Book {
        id: id(number.into()),
        title: format!("book {number}"),
        hash: ContentHash::from_bytes(hash),
        added: Timestamp::from_millis(number.cast_signed()),
    }
}

/// A video of `book` added at `number` milliseconds, with a file of its own.
pub fn video(number: u64, book: BookId) -> Video {
    let mut hash = [0xff; 32];
    hash[..8].copy_from_slice(&number.to_be_bytes());
    Video {
        id: id(number.into()),
        book,
        hash: ContentHash::from_bytes(hash),
        added: Timestamp::from_millis(number.cast_signed()),
        stopped: false,
    }
}

/// An underline over `ranges`, or nothing for ranges that no mark has.
pub fn mark(number: u128, ranges: &[(u32, u32)]) -> Option<NewMark> {
    let ranges: Result<Vec<_>, _> = ranges
        .iter()
        .map(|&(start, end)| CharRange::new(start, end))
        .collect();
    Some(NewMark {
        id: id(number),
        kind: MarkKind::Underline,
        ranges: MarkRanges::try_from(ranges.ok()?).ok()?,
        words: MarkWords::try_from(format!("words {number}")).ok()?,
        sure: Sureness::try_from(0.75).ok()?,
    })
}

pub fn page(index: u32, text: &str) -> PageText {
    PageText {
        page: PageIndex::new(index),
        text: text.to_owned(),
    }
}

/// An active question of no book.
pub fn question(number: u128) -> Question {
    Question {
        id: id(number),
        book: None,
        format: "sample".to_owned(),
        content: format!("{{\"number\":{number}}}"),
        origin: Origin::Book,
        quotes: Vec::new(),
        state: QuestionState::Active,
        mark: None,
    }
}

/// A good answer to `question`, given at `number` milliseconds.
pub fn answer(number: u64, question: QuestionId) -> Answer {
    Answer {
        id: id(number.into()),
        question,
        concept: None,
        reply: format!("reply {number}"),
        grade: Grade::Good,
        grader: Grader::Exact,
        taken_ms: 1000,
        at: Timestamp::from_millis(number.cast_signed()),
        reading: None,
    }
}

/// An event job with a key of its own, ready at 0.
pub fn job(number: u128) -> NewJob {
    NewJob {
        id: id(number),
        key: format!("key {number}"),
        work: Work::Event(EventKind::BookAdded { book: id(number) }),
        ready: Timestamp::from_millis(0),
    }
}
