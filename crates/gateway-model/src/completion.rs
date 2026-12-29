use std::fmt;

/// A finished reply.
#[derive(Clone, PartialEq, Eq)]
pub struct Completion {
    /// The reply as JSON text.
    pub json: String,
    /// The name the provider says answered.
    pub model: String,
    pub usage: Usage,
}

/// The tokens a request took, as far as the provider counts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub input: Option<u32>,
    pub output: Option<u32>,
}

impl fmt::Debug for Completion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Completion")
            .field("json_bytes", &self.json.len())
            .field("model_bytes", &self.model.len())
            .field("usage", &self.usage)
            .finish()
    }
}
