use std::collections::HashSet;
use std::sync::Arc;

use contract::{CharRange, Content, QuestionKind, Quote, Wanted};
use gateway_model::{Model, ModelError, Prompt};

use crate::error::DraftsError;
use crate::fence::running;
use crate::form::{Form, open_forms};
use crate::material::Material;
use crate::prompt::{Wish, prompt};
use crate::proof::stand;
use crate::repeats::Known;
use crate::shown::stem;
use crate::sift::{Asked, Dropped, Proven, judged};
use crate::thrown::Thrown;
use crate::{key, look};

/// The most calls one wish makes.
const ASKS: usize = 3;

/// The most questions of the book that a call is told of.
const TOLD: usize = 14;

/// Whether the true statement of a true or false question is shown.
pub type Coin = Arc<dyn Fn() -> bool + Send + Sync>;

/// What the questions of the book hold already.
#[derive(Clone, Copy)]
pub struct Book<'a> {
    pub questions: &'a [Content],
}

/// A proposed question and where its proof stands on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub content: Content,
    /// The sentences that hold the proof.
    pub sentences: CharRange,
    /// The words of the proof alone, for when its sentences are too long.
    pub words: CharRange,
}

/// Takes each draft at the moment it has passed its checks.
pub trait Hand: Send {
    fn hand(&mut self, draft: Draft);

    /// Told before [`Thrown::Known`] which questions the proposed one repeats,
    /// by their position in [`Book::questions`]. A position past its end is
    /// a draft of this wish.
    fn repeated(&mut self, _held: &[usize]) {}

    /// Told of each proposed question, or reply, that brought no draft.
    fn thrown(&mut self, _why: Thrown) {}
}

impl Hand for Vec<Draft> {
    fn hand(&mut self, draft: Draft) {
        self.push(draft);
    }
}

/// Questions a model proposes about a passage, for the learner to judge.
#[derive(Clone)]
pub struct Drafts {
    model: Arc<dyn Model>,
    coin: Coin,
}

/// What one wish has brought so far.
struct Round {
    forms: Vec<Form>,
    seen: HashSet<String>,
    given: Vec<String>,
    known: Known,
    wanted: usize,
    /// How many drafts were handed over.
    made: usize,
}

impl Round {
    fn new(book: Book, wanted: usize) -> Self {
        let told = book.questions.iter().rev().take(TOLD);
        Self {
            forms: book.questions.iter().map(Form::of).collect(),
            seen: HashSet::new(),
            given: told.map(stem).collect(),
            known: Known::of(book.questions),
            wanted,
            made: 0,
        }
    }
}

impl Drafts {
    pub fn new(model: Arc<dyn Model>, coin: Coin) -> Self {
        Self { model, coin }
    }

    /// Adds to `made` until it holds as many as `wanted`, each with its proof
    /// in the passage and past both checks, asking again for what is missing. What is in `made`
    /// stays there when a later call fails or the caller stops waiting.
    pub async fn propose(
        &self,
        material: &Material,
        wanted: Wanted,
        book: Book<'_>,
        made: &mut Vec<Draft>,
    ) -> Result<(), DraftsError> {
        let missing = usize::from(wanted.count()).saturating_sub(made.len());
        let round = Round::new(book, missing);
        match self.fill(material, wanted.kinds(), round, made).await {
            Err(why) if made.is_empty() => Err(why),
            _ => Ok(()),
        }
    }

    /// Like [`Self::propose`], but each draft goes `to` its taker at once, and
    /// a failed call is told also after drafts were handed over.
    pub async fn write(
        &self,
        material: &Material,
        wanted: Wanted,
        book: Book<'_>,
        to: &mut impl Hand,
    ) -> Result<(), DraftsError> {
        let round = Round::new(book, wanted.count().into());
        self.fill(material, wanted.kinds(), round, to).await
    }

    /// Asks until the `round` has made what it wants, or often enough.
    async fn fill(
        &self,
        material: &Material,
        kinds: &[QuestionKind],
        mut round: Round,
        to: &mut impl Hand,
    ) -> Result<(), DraftsError> {
        for _ in 0..ASKS {
            let missing = round.wanted.saturating_sub(round.made);
            if missing == 0 {
                break;
            }
            let forms = open_forms(kinds, &round.forms);
            let wish = Wish {
                forms: &forms,
                count: missing,
                given: &round.given,
            };
            let prompt = prompt(material, &wish).quickly().closely();
            let judged = match self.reply(&prompt).await? {
                Ok(reply) => self.sifted(material, &forms, &reply, &mut round.seen),
                Err(unusable) => vec![Err(unusable.into())],
            };
            self.keep(material, judged, &mut round, to).await?;
        }
        Ok(())
    }

    /// Hands over each question that passes, at once, up to the wished
    /// number, and says of each other one what threw it out.
    async fn keep(
        &self,
        material: &Material,
        judged: Vec<Result<Proven, Thrown>>,
        round: &mut Round,
        to: &mut impl Hand,
    ) -> Result<(), DraftsError> {
        for one in judged {
            if round.made >= round.wanted {
                break;
            }
            let proven = match one {
                Ok(proven) => proven,
                Err(why) => {
                    to.thrown(why);
                    continue;
                }
            };
            if let Some(why) = self.checked(material, &proven, round, to).await? {
                to.thrown(why);
            } else if let Some(draft) = draft(&material.passage, proven) {
                round.made += 1;
                to.hand(draft);
            } else {
                to.thrown(Thrown::ProofUnplaced);
            }
        }
        Ok(())
    }

    /// Why the question asks nothing new or does not pass the second look or
    /// the check of its key. `None` when it passes.
    async fn checked(
        &self,
        material: &Material,
        proven: &Proven,
        round: &mut Round,
        to: &mut impl Hand,
    ) -> Result<Option<Thrown>, DraftsError> {
        let content = &proven.content;
        round.given.push(proven.question.clone());
        let repeated = round.known.repeated(content);
        if !repeated.is_empty() {
            to.repeated(&repeated);
            return Ok(Some(Thrown::Known));
        }
        let Ok(looking) = look::prompt(content) else {
            return Ok(Some(Thrown::NotCheckable));
        };
        let looked = self.reply(&looking.quickly().exactly()).await?;
        if !look::passes(&looked.unwrap_or_default()) {
            return Ok(Some(Thrown::SecondLook));
        }
        let around = [&material.before, &material.passage.text, &material.after];
        let text = running(&around.map(String::as_str).join("\n"));
        let Ok(answering) = key::prompt(&text, content) else {
            return Ok(Some(Thrown::NotCheckable));
        };
        let answered = self.reply(&answering.quickly().exactly()).await?;
        if !key::agrees(content, &answered.unwrap_or_default()) {
            return Ok(Some(Thrown::KeyDisagrees));
        }
        round.known.add(content);
        round.forms.push(Form::of(content));
        Ok(None)
    }

    /// Each question of the reply, or why the reply has none.
    fn sifted(
        &self,
        material: &Material,
        forms: &[Form],
        reply: &str,
        seen: &mut HashSet<String>,
    ) -> Vec<Result<Proven, Thrown>> {
        let asked = Asked {
            passage: &material.passage.text,
            forms,
            coin: &*self.coin,
        };
        let Some(judged) = judged(asked, reply, seen) else {
            return vec![Err(Thrown::BadReply)];
        };
        if judged.is_empty() {
            return vec![Err(Thrown::NoneProposed)];
        }
        let thrown = |why: Dropped| Thrown::from(&why);
        judged.into_iter().map(|one| one.map_err(thrown)).collect()
    }

    /// The reply of one call. The inner error is a reply that cannot be used.
    async fn reply(&self, prompt: &Prompt) -> Result<Result<String, ModelError>, DraftsError> {
        match self.model.complete(prompt).await {
            Ok(reply) => Ok(Ok(reply.json)),
            Err(why @ (ModelError::BadReply | ModelError::CutOff | ModelError::Refused)) => {
                Ok(Err(why))
            }
            Err(why) => Err(DraftsError::Model(why)),
        }
    }
}

fn draft(passage: &Quote, proven: Proven) -> Option<Draft> {
    let (sentences, words) = stand(passage, &proven.proof)?;
    Some(Draft {
        content: proven.content,
        sentences,
        words,
    })
}
