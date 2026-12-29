use std::sync::Arc;
use std::time::Duration;

use gateway_model::Model;
use model_http::{Holding, HttpModel, Provider, Settings};

use crate::EngineError;

/// Ollama of this machine, and no other: the passage does not leave it.
const ENDPOINT: &str = "http://127.0.0.1:11434/";
const LONGEST_WAIT: Duration = Duration::from_secs(120);

/// Long enough to think over a question, short enough that a model the
/// learner has left is soon gone.
const STAY: Duration = Duration::from_secs(10 * 60);
/// Room to write questions from the longest passage that may be asked about.
pub(crate) const TO_WRITE: u32 = 32_768;
/// Room for a check alone, with its four texts at their longest.
pub(crate) const TO_JUDGE: u32 = 8_192;

pub(crate) fn ollama(model: String, context: u32) -> Result<Arc<dyn Model>, EngineError> {
    let settings = Settings {
        provider: Provider::Ollama,
        endpoint: ENDPOINT.into(),
        model,
        key: None,
        longest_wait: LONGEST_WAIT,
    };
    let model = HttpModel::new(settings).map_err(|_| EngineError::internal())?;
    let holding = Holding {
        context,
        stay: STAY,
    };
    Ok(Arc::new(model.holding(holding)))
}
