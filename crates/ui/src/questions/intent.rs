use contract::{Content, QuestionId};

use crate::new_id::new_id;

/// The id a question is sent under. It stays while the same question is tried
/// again, so that a lost reply never doubles it. A changed question is a new
/// one, because the program keeps what it first got under an id.
#[derive(Clone, Debug, Default)]
pub struct Intent(Option<(QuestionId, Content)>);

impl Intent {
    /// For a question that was sent already, or may have been.
    pub fn sent(id: QuestionId, content: Content) -> Self {
        Self(Some((id, content)))
    }

    pub fn id_for(&mut self, content: &Content) -> QuestionId {
        match &self.0 {
            Some((id, sent)) if sent == content => *id,
            _ => {
                let id = new_id();
                self.0 = Some((id, content.clone()));
                id
            }
        }
    }
}
