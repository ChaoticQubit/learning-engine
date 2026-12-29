use std::time::Duration;

use serde_json::{Value, json};

/// How Ollama is to hold a model. It loads the model anew when `context`
/// changes, so requests that share a model give the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holding {
    /// The tokens there is room for, those of the reply among them.
    pub context: u32,
    /// How long the model stays loaded after the last request.
    pub stay: Duration,
}

impl Holding {
    pub(crate) fn ask(self, request: &mut Value) {
        request["keep_alive"] = json!(self.stay.as_secs());
        request["options"]["num_ctx"] = json!(self.context);
    }
}
