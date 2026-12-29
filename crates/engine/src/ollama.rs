use std::sync::Arc;
use std::time::Duration;

use gateway_model::Model;
use model_http::{HttpModel, Provider, Settings};

use crate::EngineError;

/// Ollama of this machine, and no other: the passage does not leave it.
const ENDPOINT: &str = "http://127.0.0.1:11434/";
const LONGEST_WAIT: Duration = Duration::from_secs(120);

pub(crate) fn ollama(model: String) -> Result<Arc<dyn Model>, EngineError> {
    let settings = Settings {
        provider: Provider::Ollama,
        endpoint: ENDPOINT.into(),
        model,
        key: None,
        longest_wait: LONGEST_WAIT,
    };
    let model = HttpModel::new(settings).map_err(|_| EngineError::internal())?;
    Ok(Arc::new(model))
}
