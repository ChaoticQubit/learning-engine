use std::sync::Arc;
use std::time::Duration;

use contract::{
    BookId, CharRange, Code, Content, DraftsRequest, NewQuestion, PageIndex, PageView, Place,
    QuestionCard, QuestionState, Scope, Wanted,
};
use feature_drafts::{Book, Coin, DraftsError, Material, Thrown};
use gateway_model::Model;
use tokio::sync::mpsc;
use tokio::time::{Instant, timeout, timeout_at};
use uuid::Uuid;

use crate::passage_material::{marked_material, material, one_of_any_kind};
use crate::quoting::{Quoting, Sending, Taking};
use crate::section_name::section_name;
use crate::turns::{Turn, Turns};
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
        collect(self.write(scope, book, request).await?).await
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
        let view = self.opened(scope, book, page, until).await?;
        let material = material(page, &view, range, self.title(scope, book).await?)?;
        let character = range.start();
        let place = Place { page, character };
        let wish = Wished {
            material: self.placed(scope, book, place, material).await?,
            wanted,
            held: contents(&self.held(scope, book).await?),
            turn,
        };
        let quoting = Quoting { book, page, view };
        Ok(writing(model, wish, quoting, until))
    }

    /// One question about a run of the ranges of a mark, asked as a reader
    /// asks, but it takes no turn of the learner.
    pub(crate) async fn write_marked(
        &self,
        scope: &Scope,
        run: MarkedRun<'_>,
    ) -> Result<Tried, EngineError> {
        let model = self.model.clone().ok_or_else(no_model)?;
        let until = Instant::now() + LONGEST_REQUEST;
        let MarkedRun {
            book,
            page,
            ranges,
            held,
        } = run;
        let view = self.opened(scope, book, page, until).await?;
        let title = self.title(scope, book).await?;
        let material = marked_material(page, &view, ranges, title)?;
        let character = ranges[0].start();
        let place = Place { page, character };
        let material = self.placed(scope, book, place, material).await?;
        let mut taking = Taking {
            quoting: Quoting { book, page, view },
            made: Vec::new(),
            furthest: None,
            repeated: Vec::new(),
        };
        let sentences = material.passage.range;
        let drafts = feature_drafts::Drafts::new(model, coin());
        let asked = Book { questions: held };
        let writing = drafts.write(&material, one_of_any_kind(), asked, &mut taking);
        let done = timeout_at(until, writing).await;
        match done.map_err(|_| slow()).and_then(|done| Ok(done?)) {
            Err(why) if taking.made.is_empty() => Err(why),
            _ => Ok(Tried {
                questions: taking.made,
                furthest: taking.furthest.unwrap_or(Thrown::NoneProposed),
                repeated: taking.repeated,
                sentences,
            }),
        }
    }

    /// Whether a request of the learner for questions is being served.
    pub(crate) fn is_asked(&self, scope: Scope) -> bool {
        self.turns.is_taken(scope)
    }

    /// `NoModel` when none is set up.
    pub(crate) fn has_model(&self) -> Result<(), EngineError> {
        self.model.as_ref().map(drop).ok_or_else(no_model)
    }

    async fn opened(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
        until: Instant,
    ) -> Result<PageView, EngineError> {
        let opened = timeout_at(until, self.books.page(scope, book, page));
        opened.await.map_err(|_| slow())?
    }

    /// The material with the chapter and section it stands in.
    async fn placed(
        &self,
        scope: &Scope,
        book: BookId,
        place: Place,
        material: Material,
    ) -> Result<Material, EngineError> {
        let sections = self.books.sections(scope, book).await?;
        Ok(Material {
            section: section_name(&sections, place),
            ..material
        })
    }

    async fn title(&self, scope: &Scope, book: BookId) -> Result<String, EngineError> {
        let books = self.books.list(scope).await?;
        let found = books.into_iter().find(|card| card.id == book);
        Ok(found.map(|card| card.title).unwrap_or_default())
    }

    /// The questions of the book that the learner has not rejected.
    pub(crate) async fn held(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<QuestionCard>, EngineError> {
        let cards = self.questions.of_book(scope, book).await?.cards;
        let live = cards
            .into_iter()
            .filter(|card| card.state != QuestionState::Rejected);
        Ok(live.collect())
    }
}

pub(crate) fn contents(cards: &[QuestionCard]) -> Vec<Content> {
    cards.iter().map(|card| card.content.clone()).collect()
}

/// One run of the ranges of a mark, and the questions the book holds.
pub(crate) struct MarkedRun<'a> {
    pub(crate) book: BookId,
    pub(crate) page: PageIndex,
    pub(crate) ranges: &'a [CharRange],
    pub(crate) held: &'a [Content],
}

/// What the model brought about one run of ranges.
pub(crate) struct Tried {
    pub(crate) questions: Vec<NewQuestion>,
    /// The furthest check that threw a proposed question out.
    pub(crate) furthest: Thrown,
    /// The positions in [`MarkedRun::held`] of the questions that thrown ones
    /// repeat.
    pub(crate) repeated: Vec<usize>,
    /// The sentences that the run lies in.
    pub(crate) sentences: CharRange,
}

/// What one request is written from and for.
struct Wished {
    material: Material,
    wanted: Wanted,
    held: Vec<Content>,
    /// Given back when the writing ends.
    turn: Turn,
}

fn writing(model: Arc<dyn Model>, wish: Wished, quoting: Quoting, until: Instant) -> Writing {
    let drafts = feature_drafts::Drafts::new(model, coin());
    let (to, ready) = mpsc::channel(wish.wanted.count().into());
    let mut sending = Sending { quoting, to };
    let work = async move {
        let _turn = wish.turn;
        let asked = Book {
            questions: &wish.held,
        };
        let writing = drafts.write(&wish.material, wish.wanted, asked, &mut sending);
        let done = timeout_at(until, writing).await;
        Ok(done.map_err(|_| slow())??)
    };
    Writing::new(ready, Box::pin(work))
}

/// All the questions of a writing. An error counts only when there is none.
async fn collect(mut writing: Writing) -> Result<Vec<NewQuestion>, EngineError> {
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

fn coin() -> Coin {
    Arc::new(|| Uuid::new_v4().as_bytes()[0] & 1 == 1)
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
