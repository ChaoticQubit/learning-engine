use std::sync::Arc;

use async_trait::async_trait;
use gateway_model::{Completion, Model, ModelError, Prompt};

/// Asks `first`, and `spare` in its place while the provider does not hold it.
pub(crate) struct Fallback {
    first: Arc<dyn Model>,
    spare: Arc<dyn Model>,
}

impl Fallback {
    pub(crate) fn new(first: Arc<dyn Model>, spare: Arc<dyn Model>) -> Self {
        Self { first, spare }
    }
}

fn is_missing<T>(said: &Result<T, ModelError>) -> bool {
    matches!(said, Err(ModelError::Rejected { status: Some(404) }))
}

#[async_trait]
impl Model for Fallback {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        let said = self.first.complete(prompt).await;
        if is_missing(&said) {
            return self.spare.complete(prompt).await;
        }
        said
    }

    async fn load(&self) -> Result<(), ModelError> {
        let loaded = self.first.load().await;
        if is_missing(&loaded) {
            return self.spare.load().await;
        }
        loaded
    }
}
