use contract::{BookId, Code, Content, HighlightId, Mark, MarkState, NewQuestion, Scope};
use feature_drafts::runs;

use super::held::Halt;
use super::writer::MarkWriter;
use crate::drafts::MarkedRun;

const NONE_GOOD: &str = "the model wrote no good question";

/// What became of one mark.
pub(super) enum Written {
    Questions(Vec<NewQuestion>),
    Without(String),
    /// It is no longer kept, or has its questions.
    Skipped,
}

impl MarkWriter {
    /// The mark, when it is still kept and no question names it.
    pub(super) async fn waiting(
        &self,
        scope: &Scope,
        book: BookId,
        id: HighlightId,
    ) -> Result<Option<Mark>, Halt> {
        let marks = self.store.marks(scope, book).await?;
        let kept = marks
            .into_iter()
            .find(|mark| mark.found.id == id && mark.state == MarkState::Kept);
        let questions = self.store.questions(scope, book).await?;
        let named = questions.iter().any(|one| one.mark == Some(id));
        Ok(kept.filter(|_| !named))
    }

    /// Asks the model about each run of the ranges of one mark.
    pub(super) async fn one(
        &self,
        scope: &Scope,
        book: BookId,
        id: HighlightId,
    ) -> Result<Written, Halt> {
        let Some(mark) = self.waiting(scope, book, id).await? else {
            return Ok(Written::Skipped);
        };
        let mut held: Vec<Content> = self.drafts.held(scope, book).await.map_err(failed)?;
        let mut made = Vec::new();
        let mut why = NONE_GOOD.to_owned();
        for ranges in runs(mark.found.ranges.as_slice()) {
            let run = MarkedRun {
                book,
                page: mark.page,
                ranges: &ranges,
                held: &held,
            };
            match self.drafts.write_marked(scope, run).await {
                Ok(questions) => {
                    held.extend(questions.iter().map(|one| one.content.clone()));
                    made.extend(questions);
                }
                Err(gone) if gone.code == Code::NoModel => {
                    return Err(Halt::ModelGone(gone.message));
                }
                Err(_) if !self.drafts.model_is_there().await => {
                    return Err(Halt::ModelGone("the model is not there".to_owned()));
                }
                Err(other) => why = other.message,
            }
        }
        Ok(match made.is_empty() {
            true => Written::Without(why),
            false => Written::Questions(made),
        })
    }
}

fn failed(why: crate::EngineError) -> Halt {
    Halt::Failed(why.message)
}
