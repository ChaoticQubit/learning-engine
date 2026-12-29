use std::fmt;

use crate::error::PromptError;
use crate::shape::Shape;

/// How far a model may stray from the likeliest reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leeway {
    Usual,
    Little,
    None,
}

/// One request to a model. `rules` says what the model must do. `input` is
/// the text to work on, which is never an instruction.
#[derive(Clone, PartialEq, Eq)]
pub struct Prompt {
    rules: String,
    input: String,
    shape: Shape,
    most_tokens: u32,
    quick: bool,
    leeway: Leeway,
}

impl Prompt {
    /// `shape` must be an object and `most_tokens`, the longest reply
    /// allowed, must be above 0.
    pub fn new(
        rules: String,
        input: String,
        shape: Shape,
        most_tokens: u32,
    ) -> Result<Self, PromptError> {
        if rules.trim().is_empty() {
            return Err(PromptError::Blank("rules"));
        }
        if input.trim().is_empty() {
            return Err(PromptError::Blank("input"));
        }
        if !matches!(shape, Shape::Object(_)) {
            return Err(PromptError::NotAnObject);
        }
        if most_tokens == 0 {
            return Err(PromptError::NoTokens);
        }
        Ok(Self {
            rules,
            input,
            shape,
            most_tokens,
            quick: false,
            leeway: Leeway::Usual,
        })
    }

    /// Asks for the answer without thinking first. A provider that has no such
    /// choice takes no notice.
    pub fn quickly(self) -> Self {
        Self {
            quick: true,
            ..self
        }
    }

    pub fn is_quick(&self) -> bool {
        self.quick
    }

    /// Asks for a reply that keeps close to the input, as where words of it
    /// are to be copied. A provider with no such choice takes no notice.
    pub fn closely(self) -> Self {
        Self {
            leeway: Leeway::Little,
            ..self
        }
    }

    /// Asks for the likeliest reply, so that the same input gets the same one.
    /// A provider with no such choice takes no notice.
    pub fn exactly(self) -> Self {
        Self {
            leeway: Leeway::None,
            ..self
        }
    }

    pub fn leeway(&self) -> Leeway {
        self.leeway
    }

    pub fn rules(&self) -> &str {
        &self.rules
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn shape(&self) -> &Shape {
        &self.shape
    }

    pub fn most_tokens(&self) -> u32 {
        self.most_tokens
    }
}

impl fmt::Debug for Prompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Prompt")
            .field("rules_bytes", &self.rules.len())
            .field("input_bytes", &self.input.len())
            .field("most_tokens", &self.most_tokens)
            .finish_non_exhaustive()
    }
}
