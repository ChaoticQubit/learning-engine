use std::collections::HashSet;
use std::sync::Arc;

use contract::{CharRange, Content, Quote, Wanted};
use gateway_model::{Model, ModelError, Prompt};

use crate::error::DraftsError;
use crate::fence::running;
use crate::form::{Form, open_forms};
use crate::material::Material;
use crate::prompt::{Wish, prompt};
use crate::proof::stand;
use crate::repeats::Known;
use crate::shown::stem;
use crate::sift::{Asked, Proven, judged};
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
}

impl Round {
    fn new(book: Book, wanted: u8) -> Self {
        let told = book.questions.iter().rev().take(TOLD);
        Self {
            forms: book.questions.iter().map(Form::of).collect(),
            seen: HashSet::new(),
            given: told.map(stem).collect(),
            known: Known::of(book.questions),
            wanted: wanted.into(),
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
        let mut round = Round::new(book, wanted.count());
        for _ in 0..ASKS {
            let missing = round.wanted.saturating_sub(made.len());
            if missing == 0 {
                break;
            }
            let forms = open_forms(wanted.kinds(), &round.forms);
            let wish = Wish {
                forms: &forms,
                count: missing,
                given: &round.given,
            };
            let prompt = prompt(material, &wish).quickly().closely();
            let reply = match self.reply(&prompt).await {
                Ok(reply) => reply,
                Err(why) => return unless_made(made, why),
            };
            let proven = self.sifted(material, &forms, &reply, &mut round.seen);
            if let Err(why) = self.keep(material, proven, &mut round, made).await {
                return unless_made(made, why);
            }
        }
        Ok(())
    }

    /// Adds to `made` each of `proven` that passes, at once, up to the wished
    /// number.
    async fn keep(
        &self,
        material: &Material,
        proven: Vec<Proven>,
        round: &mut Round,
        made: &mut Vec<Draft>,
    ) -> Result<(), DraftsError> {
        for proven in proven {
            if made.len() >= round.wanted {
                break;
            }
            if self.checked(material, &proven, round).await? {
                made.extend(draft(&material.passage, proven));
            }
        }
        Ok(())
    }

    /// Whether the question asks something new and passes the second look and
    /// the check of its key.
    async fn checked(
        &self,
        material: &Material,
        proven: &Proven,
        round: &mut Round,
    ) -> Result<bool, DraftsError> {
        let content = &proven.content;
        round.given.push(proven.question.clone());
        if round.known.repeats(content) {
            return Ok(false);
        }
        let Ok(looking) = look::prompt(content) else {
            return Ok(false);
        };
        if !look::passes(&self.reply(&looking.quickly().exactly()).await?) {
            return Ok(false);
        }
        let around = [&material.before, &material.passage.text, &material.after];
        let text = running(&around.map(String::as_str).join("\n"));
        let Ok(answering) = key::prompt(&text, content) else {
            return Ok(false);
        };
        let agrees = key::agrees(content, &self.reply(&answering.quickly().exactly()).await?);
        if agrees {
            round.known.add(content);
            round.forms.push(Form::of(content));
        }
        Ok(agrees)
    }

    fn sifted(
        &self,
        material: &Material,
        forms: &[Form],
        reply: &str,
        seen: &mut HashSet<String>,
    ) -> Vec<Proven> {
        let asked = Asked {
            passage: &material.passage.text,
            forms,
            coin: &*self.coin,
        };
        let judged = judged(asked, reply, seen).into_iter().flatten();
        judged.filter_map(Result::ok).collect()
    }

    /// The reply of one call. An unusable reply is empty.
    async fn reply(&self, prompt: &Prompt) -> Result<String, DraftsError> {
        match self.model.complete(prompt).await {
            Ok(reply) => Ok(reply.json),
            Err(ModelError::BadReply | ModelError::CutOff | ModelError::Refused) => {
                Ok(String::new())
            }
            Err(why) => Err(DraftsError::Model(why)),
        }
    }
}

/// A later failure keeps what was made. With nothing made it is the answer.
fn unless_made(made: &[Draft], why: DraftsError) -> Result<(), DraftsError> {
    if made.is_empty() { Err(why) } else { Ok(()) }
}

fn draft(passage: &Quote, proven: Proven) -> Option<Draft> {
    let (sentences, words) = stand(passage, &proven.proof)?;
    Some(Draft {
        content: proven.content,
        sentences,
        words,
    })
}
