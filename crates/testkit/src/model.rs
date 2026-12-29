use std::collections::VecDeque;
use std::future::{pending, poll_fn};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::task::Poll;

use async_trait::async_trait;
use gateway_model::{Completion, Model, ModelError, Prompt, Usage};

/// A model that says what the test tells it to, one reply for each call.
#[derive(Default)]
pub struct ScriptedModel {
    replies: Mutex<VecDeque<Result<String, ModelError>>>,
    asked: Mutex<Vec<Prompt>>,
    silent: bool,
    held: AtomicBool,
}

impl ScriptedModel {
    pub fn saying(replies: impl IntoIterator<Item = Result<String, ModelError>>) -> Self {
        Self {
            replies: Mutex::new(replies.into_iter().collect()),
            ..Self::default()
        }
    }

    /// Like [`Self::saying`], but a call after the last reply never ends. A
    /// model that was not to be asked again fails the test otherwise.
    pub fn silent_after(replies: impl IntoIterator<Item = Result<String, ModelError>>) -> Self {
        Self {
            silent: true,
            ..Self::saying(replies)
        }
    }

    /// Like [`Self::saying`], but no call ends before [`Self::release`].
    pub fn held(replies: impl IntoIterator<Item = Result<String, ModelError>>) -> Self {
        Self {
            held: AtomicBool::new(true),
            ..Self::saying(replies)
        }
    }

    pub fn release(&self) {
        self.held.store(false, Ordering::SeqCst);
    }

    async fn released(&self) {
        poll_fn(|context| {
            if self.held.load(Ordering::SeqCst) {
                context.waker().wake_by_ref();
                return Poll::Pending;
            }
            Poll::Ready(())
        })
        .await;
    }

    /// The prompts of the calls so far.
    pub fn asked(&self) -> Vec<Prompt> {
        locked(&self.asked).clone()
    }

    pub fn calls(&self) -> usize {
        locked(&self.asked).len()
    }
}

fn locked<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().expect("no test panics while holding it")
}

#[async_trait]
impl Model for ScriptedModel {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        locked(&self.asked).push(prompt.clone());
        self.released().await;
        let next = locked(&self.replies).pop_front();
        if next.is_none() && self.silent {
            pending::<()>().await;
        }
        let reply = next.expect("no reply was scripted for this call");
        Ok(Completion {
            json: reply?,
            model: "scripted".into(),
            usage: Usage::default(),
        })
    }
}
