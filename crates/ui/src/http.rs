use async_trait::async_trait;
use contract::{
    AddedBook, AnswerId, BookCard, BookId, BookQuestions, BookScore, BookView, CharRange, Code,
    DraftsRequest, ErrorBody, JudgeRequest, Judgement, KEY_HEADER, KEY_SCHEME, ModelState,
    NewQuestion, PageIndex, PageSize, PageView, QuestionCard, QuestionId, Quote, Reply, Round,
    RoundRequest, Section, StudyCards, Verdict,
};
use gloo_net::Error;
use gloo_net::http::{Request, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::abort::Abort;
use crate::backend::Backend;
use crate::drafts_stream::read_drafts;
use crate::error::BackendError;
use crate::kept_key;
use crate::response::{check, parse};
use crate::routes;

const JSON: &str = "application/json";
const LINES: &str = "application/x-ndjson";

/// The program that served the screens, spoken to over HTTP.
#[derive(Clone, Copy, Debug, Default)]
pub struct HttpBackend;

#[async_trait(?Send)]
impl Backend for HttpBackend {
    async fn add_book(&self, title: &str, pdf: Vec<u8>) -> Result<AddedBook, BackendError> {
        let file = js_sys::Uint8Array::from(pdf.as_slice());
        let request = Request::post(&routes::books(Some(title)));
        let request = request.header("content-type", "application/pdf").body(file);
        read(request).await
    }

    async fn books(&self) -> Result<Vec<BookCard>, BackendError> {
        get(&routes::books(None)).await
    }

    async fn book(&self, book: BookId) -> Result<BookView, BackendError> {
        get(&routes::book(book)).await
    }

    async fn labels(&self, book: BookId) -> Result<Vec<Option<String>>, BackendError> {
        get(&routes::labels(book)).await
    }

    async fn sections(&self, book: BookId) -> Result<Vec<Section>, BackendError> {
        get(&routes::sections(book)).await
    }

    async fn round(&self, asked: &RoundRequest) -> Result<Round, BackendError> {
        post(&routes::rounds(), asked).await
    }

    async fn sizes(&self, book: BookId) -> Result<Vec<PageSize>, BackendError> {
        get(&routes::sizes(book)).await
    }

    async fn score(&self, book: BookId) -> Result<BookScore, BackendError> {
        get(&routes::score(book)).await
    }

    async fn page(&self, book: BookId, page: PageIndex) -> Result<PageView, BackendError> {
        get(&routes::page(book, page)).await
    }

    async fn picture(
        &self,
        book: BookId,
        page: PageIndex,
        side: u32,
    ) -> Result<Vec<u8>, BackendError> {
        let path = routes::picture(book, page, side);
        sent(Request::get(&path).build()).await
    }

    async fn quote(
        &self,
        book: BookId,
        page: PageIndex,
        range: CharRange,
    ) -> Result<Quote, BackendError> {
        post(&routes::quote(book, page), &range).await
    }

    async fn questions(&self, book: BookId) -> Result<BookQuestions, BackendError> {
        get(&routes::questions(book)).await
    }

    async fn save(&self, question: &NewQuestion) -> Result<QuestionCard, BackendError> {
        post(&routes::new_question(), question).await
    }

    async fn replace(
        &self,
        old: QuestionId,
        question: &NewQuestion,
    ) -> Result<QuestionCard, BackendError> {
        post(&routes::replace(old), question).await
    }

    async fn accept(&self, question: QuestionId) -> Result<(), BackendError> {
        post_nothing(&routes::accept(question)).await
    }

    async fn reject(&self, question: QuestionId) -> Result<(), BackendError> {
        post_nothing(&routes::reject(question)).await
    }

    async fn restore(&self, question: QuestionId) -> Result<(), BackendError> {
        post_nothing(&routes::restore(question)).await
    }

    async fn cards(&self, limit: u32) -> Result<StudyCards, BackendError> {
        get(&routes::study_cards(limit)).await
    }

    async fn answer(&self, reply: &Reply) -> Result<Verdict, BackendError> {
        post(&routes::answers(), reply).await
    }

    async fn ask_judge(
        &self,
        question: QuestionId,
        answer: AnswerId,
    ) -> Result<Verdict, BackendError> {
        let asked = JudgeRequest { question };
        post(&routes::answer_ruling(answer), &asked).await
    }

    async fn judge(&self, said: &Judgement) -> Result<Verdict, BackendError> {
        post(&routes::judgements(), said).await
    }
    async fn model(&self) -> Result<ModelState, BackendError> {
        get(&routes::model()).await
    }
    async fn drafts(
        &self,
        book: BookId,
        asked: &DraftsRequest,
        came: &mut dyn FnMut(NewQuestion),
    ) -> Result<(), BackendError> {
        let abort = Abort::new();
        let request = Request::post(&routes::drafts(book))
            .header("accept", LINES)
            .abort_signal(abort.signal().as_ref());
        let response = answered(request.json(asked)).await?;
        if !response.ok() {
            return whole(response).await.map(drop);
        }
        read_drafts(response.body(), asked.wanted.count(), came).await
    }
}

pub(crate) async fn get<T: DeserializeOwned>(path: &str) -> Result<T, BackendError> {
    read(Request::get(path).build()).await
}

pub(crate) async fn post<T: DeserializeOwned>(
    path: &str,
    body: &impl Serialize,
) -> Result<T, BackendError> {
    read(Request::post(path).json(body)).await
}

pub(crate) async fn post_nothing(path: &str) -> Result<(), BackendError> {
    let request = Request::post(path).header("content-type", JSON);
    sent(request.build()).await.map(drop)
}

async fn read<T: DeserializeOwned>(request: Result<Request, Error>) -> Result<T, BackendError> {
    parse(&sent(request).await?)
}

/// The body of a successful answer to `request`.
async fn sent(request: Result<Request, Error>) -> Result<Vec<u8>, BackendError> {
    whole(answered(request).await?).await
}

/// Every call goes through here, which is where it gets the key.
async fn answered(request: Result<Request, Error>) -> Result<Response, BackendError> {
    let request = request.map_err(|_| unsendable())?;
    if let Some(key) = kept_key::kept() {
        let said = format!("{KEY_SCHEME}{key}");
        request.headers().set(KEY_HEADER, &said);
    }
    request.send().await.map_err(|_| BackendError::NotThere)
}

async fn whole(response: Response) -> Result<Vec<u8>, BackendError> {
    let status = response.status();
    let body = response.binary().await;
    let body = body.map_err(|_| BackendError::NotThere)?;
    check(status, &body)?;
    Ok(body)
}

fn unsendable() -> BackendError {
    BackendError::Answered(ErrorBody {
        code: Code::BadRequest,
        message: "the request could not be made".to_owned(),
    })
}
