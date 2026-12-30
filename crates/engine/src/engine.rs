use std::path::Path;
use std::sync::Arc;

use gateway_model::Model;
use gateway_pdf::PdfReader;
use gateway_store::Store;
use pdf_local::LocalPdf;
use store_sqlite::SqliteStore;

use crate::clock::SystemClock;
use crate::ollama::{TO_JUDGE, TO_WRITE, ollama};
use crate::{Books, Clock, Drafts, EngineError, Questions, Study};

/// What the engine works with.
pub struct Parts {
    pub store: Arc<dyn Store>,
    pub pdf: Arc<dyn PdfReader>,
    pub clock: Arc<dyn Clock>,
}

/// The whole app behind one handle. A clone shares everything.
#[derive(Clone)]
pub struct Engine {
    books: Books,
    questions: Questions,
    study: Study,
    drafts: Drafts,
}

impl Engine {
    pub fn new(parts: Parts) -> Self {
        let Parts { store, pdf, clock } = parts;
        let books = Books::new(store.clone(), pdf, clock.clone());
        let questions = Questions::new(store.clone());
        Self {
            study: Study::new(store, clock, books.library()),
            drafts: Drafts::new(books.clone(), questions.clone()),
            books,
            questions,
        }
    }

    /// The engine on the database file at `path`, which is made when needed.
    pub fn open(path: &Path) -> Result<Self, EngineError> {
        Self::open_with(path, Arc::new(LocalPdf))
    }

    /// Like [`Engine::open`], with the PDF reader the program chooses.
    pub fn open_with(path: &Path, pdf: Arc<dyn PdfReader>) -> Result<Self, EngineError> {
        let store = SqliteStore::open(path)?;
        Ok(Self::new(Parts {
            store: Arc::new(store),
            pdf,
            clock: Arc::new(SystemClock),
        }))
    }

    /// The engine with a model to propose questions. Without one it does
    /// everything else.
    pub fn with_model(self, model: Arc<dyn Model>) -> Self {
        Self {
            drafts: self.drafts.clone().asking(model),
            ..self
        }
    }

    /// [`Self::with_model`] and [`Self::with_judge`] with the model of that name
    /// in Ollama on this machine.
    pub fn with_ollama(self, model: String) -> Result<Self, EngineError> {
        let model = ollama(model, TO_WRITE)?;
        Ok(self.with_model(model.clone()).with_judge(model))
    }

    /// [`Self::with_judge`] with the model of that name in Ollama on this
    /// machine, which may be a smaller one than writes the questions.
    /// While Ollama does not hold it, a judge set before stands in.
    pub fn with_ollama_judge(self, model: String) -> Result<Self, EngineError> {
        Ok(self.with_first_judge(ollama(model, TO_JUDGE)?))
    }

    /// Like [`Self::with_judge`], but the judge set before is kept and asked
    /// when the provider does not hold `model`.
    pub fn with_first_judge(self, model: Arc<dyn Model>) -> Self {
        Self {
            study: self.study.clone().judging_first(model),
            ..self
        }
    }

    /// The engine with a model that judges answers in own words. It is sent the
    /// learner's words: give only one the learner agreed to send them to.
    pub fn with_judge(self, model: Arc<dyn Model>) -> Self {
        Self {
            study: self.study.clone().judging(model),
            ..self
        }
    }

    pub fn drafts(&self) -> Drafts {
        self.drafts.clone()
    }

    pub fn books(&self) -> Books {
        self.books.clone()
    }

    pub fn questions(&self) -> Questions {
        self.questions.clone()
    }

    pub fn study(&self) -> Study {
        self.study.clone()
    }
}
