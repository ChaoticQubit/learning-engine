use contract::{
    BookId, CharRange, Code, HighlightId, Mark, MarkState, NewQuestion, PageIndex, QuestionCard,
    QuestionId, Quote, Scope,
};
use feature_drafts::{Thrown, runs};

use super::held::Halt;
use super::writer::MarkWriter;
use crate::EngineError;
use crate::drafts::{MarkedRun, Tried, contents};

const NO_TEXT: &str = "the mark has no text";

/// What became of one mark.
pub(super) enum Written {
    Questions(Vec<NewQuestion>),
    Without {
        why: String,
        /// The held questions at the mark that the only thrown ones repeat.
        repeats: Vec<QuestionId>,
    },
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
        let cards = self.drafts.held(scope, book).await.map_err(failed)?;
        let mut held = contents(&cards);
        let mut repeats = Vec::new();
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
                    repeats.extend(at_mark(&cards, mark.page, &tried));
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
        if unasked.is_some() || thrown != Some(Thrown::Known) {
            repeats.clear();
        }
        let said = thrown.map(|why| why.words().to_owned());
        let why = unasked.or(said).unwrap_or_else(|| NO_TEXT.to_owned());
        Ok(Written::Without { why, repeats })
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

/// Of the held questions that the run repeats, those with a quote in its
/// sentences.
fn at_mark(
    cards: &[QuestionCard],
    page: PageIndex,
    tried: &Tried,
) -> impl Iterator<Item = QuestionId> {
    let sentences = tried.sentences;
    let stands = move |quote: &Quote| quote.page == page && overlap(quote.range, sentences);
    let repeated = tried.repeated.iter().filter_map(|&at| cards.get(at));
    let there = repeated.filter(move |card| card.quotes.iter().any(stands));
    there.map(|card| card.id)
}

fn overlap(one: CharRange, other: CharRange) -> bool {
    one.start() < other.end() && other.start() < one.end()
}

fn failed(why: EngineError) -> Halt {
    Halt::Failed(why.message)
}
