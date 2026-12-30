use std::sync::Arc;
use std::time::Duration;

use contract::{
    BookId, CharRange, Code, Content, DraftsRequest, NewQuestion, PageIndex, PageView, Place,
    QuestionId, QuestionState, Quote, Scope,
};
use feature_drafts::{Book, Coin, Draft, DraftsError, Hand, Material, Surroundings, surroundings};
use feature_library::{passage, quote};
use gateway_model::Model;
use tokio::sync::mpsc::{self, Sender};
use tokio::time::{Instant, timeout, timeout_at};
use uuid::Uuid;

use crate::section_name::section_name;
use crate::turns::Turns;
use crate::writing::Writing;
use crate::{Books, EngineError, Questions};

const LONGEST_REQUEST: Duration = Duration::from_secs(120);
const LONGEST_PROBE: Duration = Duration::from_secs(5);
/// Long enough to hear that the learner stopped the wish before.
const LONGEST_STOP: Duration = Duration::from_secs(2);

/// Questions a model proposes about a passage. Nothing of them is saved.
#[derive(Clone)]
pub struct Drafts {
    books: Books,
    questions: Questions,
    model: Option<Arc<dyn Model>>,
    turns: Turns,
}

impl Drafts {
    pub(crate) fn new(books: Books, questions: Questions) -> Self {
        Self {
            books,
            questions,
            model: None,
            turns: Turns::default(),
        }
    }

    pub(crate) fn asking(self, model: Arc<dyn Model>) -> Self {
        Self {
            model: Some(model),
            ..self
        }
    }

    pub async fn model_is_there(&self) -> bool {
        let Some(model) = &self.model else {
            return false;
        };
        let ready = timeout(LONGEST_PROBE, model.ready()).await;
        matches!(ready, Ok(Ok(())))
    }

    /// New questions about the passage, each with the sentences of its proof
    /// as its quote. Empty when the model gave no good one. One request at a
    /// time for each learner.
    pub async fn propose(
        &self,
        scope: &Scope,
        book: BookId,
        request: DraftsRequest,
    ) -> Result<Vec<NewQuestion>, EngineError> {
        let mut writing = self.write(scope, book, request).await?;
        let mut made = Vec::new();
        while let Some(next) = writing.next().await {
            match next {
                Ok(question) => made.push(question),
                Err(why) if made.is_empty() => return Err(why),
                Err(_) => {}
            }
        }
        Ok(made)
    }

    /// Like [`Self::propose`], but each question comes as soon as it is ready,
    /// and what ended the writing early is told also after the first.
    pub async fn write(
        &self,
        scope: &Scope,
        book: BookId,
        request: DraftsRequest,
    ) -> Result<Writing, EngineError> {
        let model = self.model.clone().ok_or_else(no_model)?;
        let busy = || EngineError::new(Code::Refused, "questions are already being written");
        let turn = self.turns.take(*scope, LONGEST_STOP).await;
        let turn = turn.ok_or_else(busy)?;
        let until = Instant::now() + LONGEST_REQUEST;
        let DraftsRequest {
            page,
            range,
            wanted,
        } = request;
        let opened = timeout_at(until, self.books.page(scope, book, page));
        let view = opened.await.map_err(|_| slow())??;
        let mut material = material(page, &view, range, self.title(scope, book).await?)?;
        let character = material.passage.range.start();
        let place = Place { page, character };
        material.section = self.section(scope, book, place).await?;
        let held = self.held(scope, book).await?;
        let drafts = feature_drafts::Drafts::new(model, coin());
        let (to, ready) = mpsc::channel(wanted.count().into());
        let mut quoting = Quoting {
            book,
            page,
            view,
            to,
        };
        let work = async move {
            let _turn = turn;
            let asked = Book { questions: &held };
            let writing = drafts.write(&material, wanted, asked, &mut quoting);
            let done = timeout_at(until, writing).await;
            Ok(done.map_err(|_| slow())??)
        };
        Ok(Writing::new(ready, Box::pin(work)))
    }

    async fn title(&self, scope: &Scope, book: BookId) -> Result<String, EngineError> {
        let books = self.books.list(scope).await?;
        let found = books.into_iter().find(|card| card.id == book);
        Ok(found.map(|card| card.title).unwrap_or_default())
    }

    async fn section(
        &self,
        scope: &Scope,
        book: BookId,
        place: Place,
    ) -> Result<Option<String>, EngineError> {
        let sections = self.books.sections(scope, book).await?;
        Ok(section_name(&sections, place))
    }

    /// The questions of the book that the learner has not rejected.
    async fn held(&self, scope: &Scope, book: BookId) -> Result<Vec<Content>, EngineError> {
        let cards = self.questions.of_book(scope, book).await?.cards;
        let live = cards
            .into_iter()
            .filter(|card| card.state != QuestionState::Rejected);
        Ok(live.map(|card| card.content).collect())
    }
}

/// The mark in its sentences, with what stands around them. The mark alone,
/// when its sentences are more than can be asked about.
fn material(
    page: PageIndex,
    view: &PageView,
    range: CharRange,
    title: String,
) -> Result<Material, EngineError> {
    let mark = passage(page, view, range)?;
    let marked = mark.text.clone();
    let around = surroundings(&view.text, mark.range);
    let around =
        around.and_then(|around| Some((passage(page, view, around.sentences).ok()?, around)));
    let (passage, before, after) = match around {
        Some((held, Surroundings { before, after, .. })) => (held, before, after),
        None => (mark, String::new(), String::new()),
    };
    Ok(Material {
        passage,
        marked,
        before,
        after,
        title,
        section: None,
    })
}

fn coin() -> Coin {
    Arc::new(|| Uuid::new_v4().as_bytes()[0] & 1 == 1)
}

/// Hands each draft on as a question to save. One whose proof cannot be
/// quoted is left.
struct Quoting {
    book: BookId,
    page: PageIndex,
    view: PageView,
    to: Sender<NewQuestion>,
}

impl Hand for Quoting {
    fn hand(&mut self, draft: Draft) {
        let Some(quote) = quoted(self.page, &self.view, &draft) else {
            return;
        };
        let sent = self.to.try_send(NewQuestion {
            id: QuestionId::from_uuid(Uuid::new_v4()),
            book: self.book,
            quotes: vec![quote],
            content: draft.content,
        });
        assert!(sent.is_ok(), "no more drafts than were wished for");
    }
}

/// The sentences of the proof, or its own words when they are too long to save.
fn quoted(page: PageIndex, view: &PageView, draft: &Draft) -> Option<Quote> {
    let sentences = quote(page, view, draft.sentences);
    sentences.or_else(|_| quote(page, view, draft.words)).ok()
}

fn slow() -> EngineError {
    EngineError::new(Code::Unavailable, "the model took too long")
}

pub(crate) fn no_model() -> EngineError {
    EngineError::new(Code::NoModel, "no model is set up")
}

impl From<DraftsError> for EngineError {
    fn from(why: DraftsError) -> Self {
        let DraftsError::Model(why) = why;
        why.into()
    }
}
