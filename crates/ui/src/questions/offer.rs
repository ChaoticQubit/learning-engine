use contract::ModelState;

use crate::error::BackendError;

const NO_MODEL: &str = "No model on this computer. To have questions proposed, run Ollama with a model and start the program with --ollama and its name.";

/// What the page shows about proposals, from what is known of the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    Nothing,
    NoModel(&'static str),
    Failed(BackendError),
    Ask,
}

/// Without a model nothing is said until words are `picked`.
pub fn offer(model: Option<&Result<ModelState, BackendError>>, picked: bool) -> Offer {
    match model {
        Some(Ok(state)) if state.ready => Offer::Ask,
        Some(Ok(_)) if picked => Offer::NoModel(NO_MODEL),
        Some(Err(why)) if picked => Offer::Failed(why.clone()),
        _ => Offer::Nothing,
    }
}
