use async_trait::async_trait;

use crate::completion::Completion;
use crate::error::ModelError;
use crate::prompt::Prompt;

/// What a language model provider implements. A call sends a single request
/// and leaves retrying to the caller. `Ok` means the model finished and its
/// reply parses as JSON.
#[async_trait]
pub trait Model: Send + Sync {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError>;

    /// Whether a call can be expected to reach the model, without making one.
    /// A provider that cannot tell says that it can.
    async fn ready(&self) -> Result<(), ModelError> {
        Ok(())
    }

    /// Has the model loaded before it is needed, without a call. A provider
    /// that holds nothing ahead does nothing.
    async fn load(&self) -> Result<(), ModelError> {
        Ok(())
    }
}
