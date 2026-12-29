use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use contract::{CharRange, PageIndex, QuestionKind, Quote, Wanted};
use feature_drafts::Drafts;
use gateway_model::{Completion, Model, ModelError, Prompt, Usage};
use serde_json::{Value, json};

pub(crate) const PASSAGE: &str = "Habit is thus the enormous fly-wheel of soci-\nety, its most precious conser-\nvative agent. It alone is what keeps us all within the bounds of ordinance, and saves the children of fortune from the envious uprisings of the poor.";

/// A model that says what the test tells it to, one reply for each call.
#[derive(Default)]
pub(crate) struct Scripted {
    replies: Mutex<VecDeque<Result<String, ModelError>>>,
    pub(crate) asked: Mutex<Vec<Prompt>>,
    slow: bool,
}

#[async_trait]
impl Model for Scripted {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        self.asked
            .lock()
            .expect("not poisoned")
            .push(prompt.clone());
        if self.slow {
            tokio::time::sleep(Duration::from_secs(600)).await;
        }
        let next = self.replies.lock().expect("not poisoned").pop_front();
        let json = next.expect("no reply was scripted for this call")?;
        Ok(Completion {
            json,
            model: "scripted".into(),
            usage: Usage::default(),
        })
    }
}

impl Scripted {
    pub(crate) fn saying(
        replies: impl IntoIterator<Item = Result<String, ModelError>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().collect()),
            ..Self::default()
        })
    }

    /// A model that answers only after ten minutes.
    pub(crate) fn slow() -> Arc<Self> {
        Arc::new(Self {
            slow: true,
            ..Self::default()
        })
    }

    pub(crate) fn calls(&self) -> usize {
        self.asked.lock().expect("not poisoned").len()
    }
}

pub(crate) fn reply(questions: &[Value]) -> Result<String, ModelError> {
    Ok(json!({ "questions": questions }).to_string())
}

pub(crate) fn typed(question: &str, answer: &str) -> Value {
    json!({
        "proof": "the enormous fly-wheel of society",
        "kind": "typed",
        "question": question,
        "answer": answer,
        "wrong": ["a brake"],
    })
}

pub(crate) fn good() -> Value {
    typed("What does James call the fly-wheel of society?", "Habit")
}

pub(crate) fn quote(text: &str) -> Quote {
    Quote {
        text: text.into(),
        page: PageIndex::new(0),
        range: CharRange::new(0, 10).expect("a range"),
        boxes: Vec::new(),
    }
}

pub(crate) fn wish(count: u8) -> Wanted {
    let kinds = vec![
        QuestionKind::Typed,
        QuestionKind::Blank,
        QuestionKind::Choice,
    ];
    Wanted::new(kinds, count).expect("a fair wish")
}

pub(crate) fn drafts(model: &Arc<Scripted>) -> Drafts {
    Drafts::new(model.clone())
}
