use contract::{DraftLine, NewQuestion, QuestionId};

use crate::error::BackendError;
use crate::response::unreadable;

/// The most bytes one line of the answer may have.
pub const MOST_LINE: usize = 64 * 1024;

/// The answer to a wish, read as its bytes come. A piece may end anywhere, also
/// inside a letter, so a line is read only when its end is there.
#[derive(Debug)]
pub struct DraftLines {
    most: usize,
    pending: Vec<u8>,
    came: Vec<QuestionId>,
    ended: bool,
}

impl DraftLines {
    /// `most` is the number of questions that were asked for.
    pub fn new(most: u8) -> Self {
        Self {
            most: most.into(),
            pending: Vec::new(),
            came: Vec::new(),
            ended: false,
        }
    }

    /// Hands each new question of `piece` to `came`. `true` once the last line
    /// is read.
    pub fn read(
        &mut self,
        piece: &[u8],
        came: &mut dyn FnMut(NewQuestion),
    ) -> Result<bool, BackendError> {
        for part in piece.split_inclusive(|byte| *byte == b'\n') {
            if self.ended {
                break;
            }
            let whole = part.strip_suffix(b"\n");
            self.hold(whole.unwrap_or(part))?;
            if whole.is_some() {
                self.line(came)?;
            }
        }
        Ok(self.ended)
    }

    /// What it means that no more bytes come.
    pub fn closed(&self) -> Result<(), BackendError> {
        if self.ended {
            Ok(())
        } else {
            Err(BackendError::NotThere)
        }
    }

    fn hold(&mut self, part: &[u8]) -> Result<(), BackendError> {
        if self.pending.len() + part.len() > MOST_LINE {
            return Err(unreadable());
        }
        self.pending.extend_from_slice(part);
        Ok(())
    }

    fn line(&mut self, came: &mut dyn FnMut(NewQuestion)) -> Result<(), BackendError> {
        let line = serde_json::from_slice::<DraftLine>(&self.pending);
        self.pending.clear();
        match line {
            Ok(DraftLine::Question(question)) => self.take(question, came)?,
            Ok(DraftLine::End { .. }) => self.ended = true,
            Ok(DraftLine::Error(why)) => return Err(BackendError::Answered(why)),
            Err(_) => {}
        }
        Ok(())
    }

    fn take(
        &mut self,
        question: NewQuestion,
        came: &mut dyn FnMut(NewQuestion),
    ) -> Result<(), BackendError> {
        if self.came.contains(&question.id) {
            return Ok(());
        }
        if self.came.len() >= self.most {
            return Err(unreadable());
        }
        self.came.push(question.id);
        came(question);
        Ok(())
    }
}
