use std::collections::HashSet;
use std::sync::Arc;

use contract::{CharRange, Content, Quote, Wanted};
use gateway_model::{Model, ModelError, Prompt};

use crate::error::DraftsError;
use crate::prompt::prompt;
use crate::proof::stand;
use crate::sift::{Proven, judged};

/// The most calls one wish makes.
const ASKS: usize = 3;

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
}

impl Drafts {
    pub fn new(model: Arc<dyn Model>) -> Self {
        Self { model }
    }

    /// Adds to `made` until it holds as many as `wanted`, each with its proof
    /// in the passage, asking again for what is missing. What is in `made`
    /// stays there when a later call fails or the caller stops waiting.
    pub async fn propose(
        &self,
        passage: &Quote,
        wanted: Wanted,
        made: &mut Vec<Draft>,
    ) -> Result<(), DraftsError> {
        let mut asked = HashSet::new();
        let mut given = Vec::new();
        for _ in 0..ASKS {
            let missing = usize::from(wanted.count()).saturating_sub(made.len());
            if missing == 0 {
                break;
            }
            let prompt = prompt(&passage.text, wanted.kinds(), missing, &given)
                .quickly()
                .closely();
            let reply = match self.reply(&prompt).await {
                Ok(reply) => reply,
                Err(why) if made.is_empty() => return Err(why),
                Err(_) => break,
            };
            let judged = judged(&passage.text, &wanted, &reply, &mut asked);
            let proven = judged.into_iter().flatten().filter_map(Result::ok);
            for proven in proven.take(missing) {
                given.push(proven.question.clone());
                made.extend(draft(passage, proven));
            }
        }
        Ok(())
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

fn draft(passage: &Quote, proven: Proven) -> Option<Draft> {
    let (sentences, words) = stand(passage, &proven.proof)?;
    Some(Draft {
        content: proven.content,
        sentences,
        words,
    })
}
