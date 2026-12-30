use async_trait::async_trait;
use contract::{
    AddedBook, AnswerId, BookCard, BookId, BookQuestions, BookScore, BookView, CharRange,
    DraftsRequest, Judgement, ModelState, NewQuestion, PageIndex, PageSize, PageView, QuestionCard,
    QuestionId, Quote, Reply, Round, RoundRequest, Section, StudyCards, Verdict,
};

use crate::error::BackendError;
use crate::videos::backend::VideoBackend;

/// Everything a screen asks the program for. A browser has one thread, so the
/// calls need not be `Send`.
#[async_trait(?Send)]
pub trait Backend: VideoBackend {
    async fn add_book(&self, title: &str, pdf: Vec<u8>) -> Result<AddedBook, BackendError>;
    async fn books(&self) -> Result<Vec<BookCard>, BackendError>;
    async fn book(&self, book: BookId) -> Result<BookView, BackendError>;
    /// The number printed on each page of a book, in page order.
    async fn labels(&self, book: BookId) -> Result<Vec<Option<String>>, BackendError>;
    /// The table of contents of a book, flat and in tree order.
    async fn sections(&self, book: BookId) -> Result<Vec<Section>, BackendError>;
    async fn round(&self, asked: &RoundRequest) -> Result<Round, BackendError>;
    /// The size of every page of a book, in page order.
    async fn sizes(&self, book: BookId) -> Result<Vec<PageSize>, BackendError>;
    async fn score(&self, book: BookId) -> Result<BookScore, BackendError>;
    async fn page(&self, book: BookId, page: PageIndex) -> Result<PageView, BackendError>;

    /// The PNG of a page, `side` pixels on its longer side.
    async fn picture(
        &self,
        book: BookId,
        page: PageIndex,
        side: u32,
    ) -> Result<Vec<u8>, BackendError>;

    async fn quote(
        &self,
        book: BookId,
        page: PageIndex,
        range: CharRange,
    ) -> Result<Quote, BackendError>;

    async fn questions(&self, book: BookId) -> Result<BookQuestions, BackendError>;
    async fn save(&self, question: &NewQuestion) -> Result<QuestionCard, BackendError>;

    async fn replace(
        &self,
        old: QuestionId,
        question: &NewQuestion,
    ) -> Result<QuestionCard, BackendError>;

    async fn accept(&self, question: QuestionId) -> Result<(), BackendError>;
    async fn reject(&self, question: QuestionId) -> Result<(), BackendError>;
    /// Takes a reject back.
    async fn restore(&self, question: QuestionId) -> Result<(), BackendError>;
    async fn cards(&self, limit: u32) -> Result<StudyCards, BackendError>;
    async fn answer(&self, reply: &Reply) -> Result<Verdict, BackendError>;
    async fn judge(&self, said: &Judgement) -> Result<Verdict, BackendError>;
    /// What the AI says of the saved reply `answer`.
    async fn ask_judge(
        &self,
        question: QuestionId,
        answer: AnswerId,
    ) -> Result<Verdict, BackendError>;

    async fn model(&self) -> Result<ModelState, BackendError>;

    /// Questions a model proposes, none saved, each handed to `came` when it
    /// is written. Dropping the call stops the writing.
    async fn drafts(
        &self,
        book: BookId,
        asked: &DraftsRequest,
        came: &mut dyn FnMut(NewQuestion),
    ) -> Result<(), BackendError>;
}
