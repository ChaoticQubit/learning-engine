use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

use async_trait::async_trait;
use contract::{
    AddedBook, AnswerId, BookCard, BookId, BookQuestions, BookScore, BookView, CharRange, Code,
    DraftsRequest, ErrorBody, Grade, Judgement, ModelState, NewQuestion, PageIndex, PageSize,
    PageView, QuestionCard, QuestionId, Quote, Reading, Reply, Round, RoundRequest, Ruling,
    Section, StudyCards, Verdict,
};
use ui::{Backend, BackendError};

use crate::fake_videos::Held;

/// How the next answer or judgement goes.
#[derive(Clone, Copy)]
pub(crate) enum Fault {
    /// Nothing arrives.
    Down,
    /// It is saved, and the reply is lost.
    Lost,
    Refuses,
}

/// A program kept in memory. It saves an id once, as the real one does.
#[derive(Default)]
pub(crate) struct Fake {
    pub(crate) videos: RefCell<Held>,
    pub(crate) faults: RefCell<VecDeque<Fault>>,
    pub(crate) saved: RefCell<HashMap<AnswerId, String>>,
    pub(crate) sent: RefCell<Vec<AnswerId>>,
    /// What the AI says, one for each time it is asked; then there is none.
    pub(crate) rulings: RefCell<VecDeque<Result<Ruling, BackendError>>>,
    /// The replies the AI was asked about.
    pub(crate) asked: RefCell<Vec<AnswerId>>,
    /// The replies a judgement was about.
    pub(crate) judged: RefCell<Vec<AnswerId>>,
    /// While set, no call comes back.
    pub(crate) held: Cell<bool>,
}

impl Fake {
    pub(crate) fn failing(faults: impl IntoIterator<Item = Fault>) -> Self {
        let fake = Self::default();
        fake.faults.borrow_mut().extend(faults);
        fake
    }

    pub(crate) fn ruling(rulings: impl IntoIterator<Item = Result<Ruling, BackendError>>) -> Self {
        let fake = Self::default();
        fake.rulings.borrow_mut().extend(rulings);
        fake
    }

    async fn released(&self) {
        poll_fn(|_| match self.held.get() {
            true => Poll::Pending,
            false => Poll::Ready(()),
        })
        .await;
    }

    async fn take(
        &self,
        id: AnswerId,
        content: String,
        grade: Grade,
    ) -> Result<Verdict, BackendError> {
        self.released().await;
        self.sent.borrow_mut().push(id);
        let fault = self.faults.borrow_mut().pop_front();
        match fault {
            Some(Fault::Down) => return Err(BackendError::NotThere),
            Some(Fault::Refuses) => return Err(refused()),
            _ => {}
        }
        let mut saved = self.saved.borrow_mut();
        let kept = saved.entry(id).or_insert_with(|| content.clone());
        assert_eq!(*kept, content, "an id came back with other content");
        match fault {
            Some(Fault::Lost) => Err(BackendError::NotThere),
            _ => Ok(verdict(grade)),
        }
    }
}

pub(crate) fn refused() -> BackendError {
    BackendError::Answered(ErrorBody {
        code: Code::Refused,
        message: "the question is not being asked".to_owned(),
    })
}

pub(crate) fn verdict(grade: Grade) -> Verdict {
    Verdict {
        grade,
        solution: "Paris".to_owned(),
        quotes: Vec::new(),
        book: None,
        due: None,
        needs_rewrite: false,
        reading: None,
        right_guess: false,
    }
}

/// The verdict the AI gives with `ruling`.
pub(crate) fn ruled(ruling: Ruling) -> Verdict {
    let reason = "You said why.".to_owned();
    Verdict {
        reading: Some(Reading { ruling, reason }),
        ..verdict(ruling.grade())
    }
}

pub(crate) fn poll_once<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

pub(crate) fn run<F: Future>(future: F) -> F::Output {
    match poll_once(pin!(future)) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the call is held"),
    }
}

/// `Paris` is right, `Lyon` is unclear, everything else is wrong. The calls
/// that no test makes find nothing there.
macro_rules! fake_backend {
    ($(fn $name:ident($($argument:ty),*) -> $found:ty;)+) => {
        #[async_trait(?Send)]
        impl Backend for Fake {
            async fn answer(&self, reply: &Reply) -> Result<Verdict, BackendError> {
                let grade = match reply.text.as_str() {
                    "Paris" => Grade::Good,
                    "Lyon" => Grade::Unsure,
                    _ => Grade::Again,
                };
                self.take(reply.id, reply.text.clone(), grade).await
            }

            async fn judge(&self, said: &Judgement) -> Result<Verdict, BackendError> {
                self.judged.borrow_mut().push(said.answer);
                let grade = if said.knew { Grade::Good } else { Grade::Again };
                self.take(said.id, said.knew.to_string(), grade).await
            }

            async fn ask_judge(
                &self,
                _: QuestionId,
                answer: AnswerId,
            ) -> Result<Verdict, BackendError> {
                self.released().await;
                self.asked.borrow_mut().push(answer);
                let next = self.rulings.borrow_mut().pop_front();
                let none = || {
                    Err(BackendError::Answered(ErrorBody {
                        code: Code::NoModel,
                        message: "no model is set up".to_owned(),
                    }))
                };
                next.unwrap_or_else(none).map(ruled)
            }

            $(async fn $name(&self, $(_: $argument),*) -> Result<$found, BackendError> {
                Err(BackendError::NotThere)
            })+
        }
    };
}

fake_backend! {
    fn sections(BookId) -> Vec<Section>;
    fn round(&RoundRequest) -> Round;
    fn labels(BookId) -> Vec<Option<String>>;
    fn sizes(BookId) -> Vec<PageSize>;
    fn add_book(&str, Vec<u8>) -> AddedBook;
    fn books() -> Vec<BookCard>;
    fn book(BookId) -> BookView;
    fn score(BookId) -> BookScore;
    fn page(BookId, PageIndex) -> PageView;
    fn picture(BookId, PageIndex, u32) -> Vec<u8>;
    fn quote(BookId, PageIndex, CharRange) -> Quote;
    fn questions(BookId) -> BookQuestions;
    fn save(&NewQuestion) -> QuestionCard;
    fn replace(QuestionId, &NewQuestion) -> QuestionCard;
    fn accept(QuestionId) -> ();
    fn reject(QuestionId) -> ();
    fn restore(QuestionId) -> ();
    fn cards(u32) -> StudyCards;
    fn model() -> ModelState;
    fn drafts(BookId, &DraftsRequest, &mut dyn FnMut(NewQuestion)) -> ();
}
