use std::sync::Arc;

use contract::{MarkQuestions, MarkQuestionsState};
use engine::{Engine, MarkWriter};
use tempfile::TempDir;
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::marked_book::{Marked, with_marks};
use crate::{Hands, engine_with};

pub(crate) const LINE: &str = "Habit is the fly-wheel of society. Memory fades without any \
    repetition. Sleep stores what was learned during the day.";
pub(crate) const MARKS: [&[(u32, u32)]; 3] = [&[(0, 34)], &[(35, 71)], &[(72, 118)]];

/// A book with three kept marks, on an engine whose model can be changed.
pub(crate) struct App {
    pub(crate) dir: TempDir,
    pub(crate) clock: Arc<Hands>,
    pub(crate) engine: Engine,
    pub(crate) made: Marked,
}

impl App {
    pub(crate) async fn new(model: &Arc<ScriptedModel>) -> Self {
        Self::with_marks_at(model, &MARKS).await
    }

    pub(crate) async fn with_marks_at(model: &Arc<ScriptedModel>, marks: &[&[(u32, u32)]]) -> Self {
        let dir = TempDir::new().expect("a folder");
        let clock = Arc::new(Hands::default());
        let engine = Self::open(&dir, &clock, model);
        let made = Marked::new(&engine, dir.path(), LINE, marks).await;
        Self {
            dir,
            clock,
            engine,
            made,
        }
    }

    pub(crate) fn open(dir: &TempDir, clock: &Arc<Hands>, model: &Arc<ScriptedModel>) -> Engine {
        let pdf = Arc::new(pdf_local::LocalPdf);
        let engine = engine_with(dir.path(), pdf, clock.clone());
        with_marks(engine.with_model(model.clone()), dir.path())
    }

    pub(crate) fn writer(&self) -> MarkWriter {
        self.engine.mark_writer().expect("switched on")
    }

    pub(crate) async fn start(&self) {
        let started = self.writer().start(&scope(1), self.made.book).await;
        started.expect("started");
    }

    pub(crate) async fn progress(&self) -> MarkQuestions {
        let progress = self.writer().progress(&scope(1), self.made.book).await;
        progress.expect("how far it is")
    }
}

pub(crate) fn far(state: MarkQuestionsState, counts: [u32; 4]) -> MarkQuestions {
    let [marks, marks_done, questions, without] = counts;
    MarkQuestions {
        state,
        marks,
        marks_done,
        questions,
        without,
        failure: None,
    }
}
