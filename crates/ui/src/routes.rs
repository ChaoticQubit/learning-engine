use std::fmt::Write;

use contract::{AnswerId, BookId, PageIndex, QuestionId};

/// The list of books, or with a title the address a new book is sent to.
pub fn books(title: Option<&str>) -> String {
    let path = "/v1/books".to_owned();
    match title {
        Some(title) => format!("{path}?title={}", escaped(title)),
        None => path,
    }
}

pub fn book(book: BookId) -> String {
    format!("/v1/books/{}", book.uuid())
}

pub fn sections(of: BookId) -> String {
    format!("{}/sections", book(of))
}

pub fn sizes(of: BookId) -> String {
    format!("{}/sizes", book(of))
}

pub fn labels(of: BookId) -> String {
    format!("{}/labels", book(of))
}

pub fn score(of: BookId) -> String {
    format!("{}/score", book(of))
}

pub fn page(of: BookId, page: PageIndex) -> String {
    format!("{}/pages/{}", book(of), page.get())
}

pub fn picture(book: BookId, of: PageIndex, side: u32) -> String {
    format!("{}/picture?side={side}", page(book, of))
}

pub fn quote(book: BookId, of: PageIndex) -> String {
    format!("{}/quote", page(book, of))
}

pub fn questions(of: BookId) -> String {
    format!("{}/questions", book(of))
}

pub fn new_question() -> String {
    "/v1/questions".to_owned()
}

pub fn accept(question: QuestionId) -> String {
    on_question(question, "accept")
}

pub fn reject(question: QuestionId) -> String {
    on_question(question, "reject")
}

pub fn restore(question: QuestionId) -> String {
    on_question(question, "restore")
}

pub fn replace(question: QuestionId) -> String {
    on_question(question, "replace")
}

pub fn study_cards(limit: u32) -> String {
    format!("/v1/study/cards?limit={limit}")
}

/// Where a round on what the learner chose is asked for.
pub fn rounds() -> String {
    "/v1/study/rounds".to_owned()
}

pub fn answers() -> String {
    "/v1/study/answers".to_owned()
}

/// Where the AI is asked about a saved reply.
pub fn answer_ruling(answer: AnswerId) -> String {
    format!("{}/{}/judge", answers(), answer.uuid())
}

pub fn judgements() -> String {
    "/v1/study/judgements".to_owned()
}

pub fn model() -> String {
    "/v1/model".to_owned()
}

pub fn drafts(of: BookId) -> String {
    format!("{}/drafts", book(of))
}

fn on_question(question: QuestionId, action: &str) -> String {
    format!("{}/{}/{action}", new_question(), question.uuid())
}

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let written = write!(out, "%{byte:02X}");
            debug_assert!(written.is_ok(), "writing to a string cannot fail");
        }
    }
    out
}
