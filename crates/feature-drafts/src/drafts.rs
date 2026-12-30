use std::collections::HashSet;
use std::sync::Arc;

use contract::{CharRange, Content, Quote, Wanted};
use gateway_model::{Model, ModelError, Prompt};

use crate::error::DraftsError;
use crate::form::{Form, open_forms};
use crate::material::Material;
use crate::prompt::{Wish, prompt};
use crate::proof::stand;
use crate::sift::{Asked, Proven, judged};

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
}

impl Round {
    fn new(book: Book) -> Self {
        let told = book.questions.iter().rev().take(TOLD);
        Self {
            forms: book.questions.iter().map(Form::of).collect(),
            seen: HashSet::new(),
            given: told.map(|content| stem(content).to_owned()).collect(),
        }
    }
}

impl Drafts {
    pub fn new(model: Arc<dyn Model>, coin: Coin) -> Self {
        Self { model, coin }
    }

    /// Adds to `made` until it holds as many as `wanted`, each with its proof
    /// in the passage, asking again for what is missing. What is in `made`
    /// stays there when a later call fails or the caller stops waiting.
    pub async fn propose(
        &self,
        material: &Material,
        wanted: Wanted,
        book: Book<'_>,
        made: &mut Vec<Draft>,
    ) -> Result<(), DraftsError> {
        let mut round = Round::new(book);
        for _ in 0..ASKS {
            let missing = usize::from(wanted.count()).saturating_sub(made.len());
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
                Err(why) if made.is_empty() => return Err(why),
                Err(_) => break,
            };
            let proven = self.sifted(material, &forms, &reply, &mut round.seen);
            for proven in proven.into_iter().take(missing) {
                round.given.push(proven.question.clone());
                round.forms.push(Form::of(&proven.content));
                made.extend(draft(&material.passage, proven));
            }
        }
        Ok(())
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

/// What a question asks, without its answer.
fn stem(content: &Content) -> &str {
    match content {
        Content::Choice(choice) => &choice.prompt,
        Content::Typed(typed) => &typed.prompt,
        Content::Cloze(cloze) => &cloze.before,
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
