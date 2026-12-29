use std::sync::Arc;

use contract::{Content, Quote, Wanted};
use gateway_model::{Model, ModelError, Prompt};

use crate::error::DraftsError;
use crate::prompt::prompt;
use crate::sift::sift;

const TRIES: usize = 2;

/// Questions a model proposes about a passage, for the learner to judge.
#[derive(Clone)]
pub struct Drafts {
    model: Arc<dyn Model>,
}

impl Drafts {
    pub fn new(model: Arc<dyn Model>) -> Self {
        Self { model }
    }

    /// At most as many as `wanted`, each with its proof in the passage. The
    /// model is asked once more only when nothing of its reply was good.
    pub async fn propose(
        &self,
        quote: &Quote,
        wanted: Wanted,
    ) -> Result<Vec<Content>, DraftsError> {
        let prompt = prompt(&quote.text, &wanted).quickly();
        for _ in 0..TRIES {
            let kept = self.ask(&prompt, &quote.text, &wanted).await?;
            if !kept.is_empty() {
                return Ok(kept);
            }
        }
        Ok(Vec::new())
    }

    /// What one reply holds that is good. An unusable reply holds nothing.
    async fn ask(
        &self,
        prompt: &Prompt,
        passage: &str,
        wanted: &Wanted,
    ) -> Result<Vec<Content>, DraftsError> {
        let reply = match self.model.complete(prompt).await {
            Ok(reply) => reply,
            Err(ModelError::BadReply | ModelError::CutOff | ModelError::Refused) => {
                return Ok(Vec::new());
            }
            Err(why) => return Err(DraftsError::Model(why)),
        };
        let sifted = sift(passage, wanted, &reply.json).unwrap_or_default();
        let good = sifted.into_iter().filter_map(Result::ok);
        Ok(good.take(usize::from(wanted.count())).collect())
    }
}
