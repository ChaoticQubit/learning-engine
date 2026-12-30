use contract::{BookId, Code, Content, HighlightId, Mark, MarkState, NewQuestion, Scope};
use feature_drafts::runs;

use super::held::Halt;
use super::writer::MarkWriter;
use crate::EngineError;
use crate::drafts::MarkedRun;

const NO_TEXT: &str = "the mark has no text";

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
        let mut thrown = None;
        let mut unasked = None;
        for ranges in runs(mark.found.ranges.as_slice()) {
            let run = MarkedRun {
                book,
                page: mark.page,
                ranges: &ranges,
                held: &held,
            };
            match self.drafts.write_marked(scope, run).await {
                Ok(tried) => {
                    held.extend(tried.questions.iter().map(|one| one.content.clone()));
                    made.extend(tried.questions);
                    thrown = thrown.max(Some(tried.furthest));
                }
                Err(error) => unasked = Some(self.cannot_ask(error).await?),
            }
        }
        if !made.is_empty() {
            return Ok(Written::Questions(made));
        }
        let said = thrown.map(|why| why.words().to_owned());
        Ok(Written::Without(
            unasked.or(said).unwrap_or_else(|| NO_TEXT.to_owned()),
        ))
    }

    /// Stops the run when the model or the store failed, so that the mark
    /// stays open. Gives the words for a mark that cannot be asked about.
    async fn cannot_ask(&self, error: EngineError) -> Result<String, Halt> {
        match error.code {
            Code::NoModel => Err(Halt::ModelGone(error.message)),
            Code::Unavailable | Code::Internal => Err(match self.drafts.model_is_there().await {
                true => Halt::Failed(error.message),
                false => Halt::ModelGone("the model is not there".to_owned()),
            }),
            Code::NotFound
            | Code::Refused
            | Code::TooLarge
            | Code::BadFile
            | Code::Locked
            | Code::NotReadable
            | Code::BadRequest
            | Code::WrongContentType
            | Code::NotAllowed
            | Code::OutOfDate
            | Code::Unknown => Ok(error.message),
        }
    }
}

fn failed(why: EngineError) -> Halt {
    Halt::Failed(why.message)
}
