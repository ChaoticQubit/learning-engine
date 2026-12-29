use std::path::Path;
use std::sync::Arc;

use gateway_pdf::PdfReader;
use gateway_store::Store;
use pdf_local::LocalPdf;
use store_sqlite::SqliteStore;

use crate::clock::SystemClock;
use crate::{Books, Clock, EngineError, Questions, Study};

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
}

impl Engine {
    pub fn new(parts: Parts) -> Self {
        let Parts { store, pdf, clock } = parts;
        Self {
            books: Books::new(store.clone(), pdf, clock.clone()),
            questions: Questions::new(store.clone()),
            study: Study::new(store, clock),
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
