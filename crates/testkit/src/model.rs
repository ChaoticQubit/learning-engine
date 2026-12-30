use std::collections::VecDeque;
use std::future::{pending, poll_fn};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::task::Poll;

use async_trait::async_trait;
use gateway_model::{Completion, Model, ModelError, Prompt, Usage};

use crate::honest::agreeing;

const NOT_HELD: ModelError = ModelError::Rejected { status: Some(404) };

/// A model that says what the test tells it to, one reply for each call.
#[derive(Default)]
pub struct ScriptedModel {
    replies: Mutex<VecDeque<Result<String, ModelError>>>,
    asked: Mutex<Vec<Prompt>>,
    silent: bool,
    held: AtomicBool,
    open: AtomicUsize,
    /// The replies given to prompts for questions, when the model agrees to
    /// every check of them.
    written: Option<Mutex<Vec<String>>>,
    loads: AtomicUsize,
    stuck: bool,
    missing: bool,
    off: AtomicBool,
    probes: AtomicUsize,
}

impl ScriptedModel {
    fn checked(&self, prompt: &Prompt) -> Option<String> {
        let written = self.written.as_ref()?;
        agreeing(prompt, &locked(written))
    }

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

    /// The replies are for the prompts that ask for questions. Every check of
    /// a question is agreed to, and takes no reply.
    pub fn agreeing(self) -> Self {
        Self {
            written: Some(Mutex::default()),
            ..self
        }
    }

    /// Like [`Self::saying`], but it is never done loading.
    pub fn never_loaded(replies: impl IntoIterator<Item = Result<String, ModelError>>) -> Self {
        Self {
            stuck: true,
            ..Self::saying(replies)
        }
    }

    /// A model the provider does not hold, however often it is asked.
    pub fn missing() -> Self {
        Self {
            missing: true,
            ..Self::default()
        }
    }

    /// Whether it says it is there from now on.
    pub fn switch(&self, on: bool) {
        self.off.store(!on, Ordering::SeqCst);
    }

    /// How often it was asked whether it is there.
    pub fn probes(&self) -> usize {
        self.probes.load(Ordering::SeqCst)
    }

    /// How often it was asked to load.
    pub fn loads(&self) -> usize {
        self.loads.load(Ordering::SeqCst)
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

    /// The prompts that ask for questions.
    pub fn writes(&self) -> Vec<Prompt> {
        let asked = self.asked().into_iter();
        asked
            .filter(|prompt| agreeing(prompt, &[]).is_none())
            .collect()
    }

    pub fn calls(&self) -> usize {
        locked(&self.asked).len()
    }

    /// The calls that are neither answered nor given up.
    pub fn open(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }
}

/// Counts a call as open for as long as this lasts.
struct Open<'a>(&'a AtomicUsize);

impl<'a> Open<'a> {
    fn of(count: &'a AtomicUsize) -> Self {
        count.fetch_add(1, Ordering::SeqCst);
        Self(count)
    }
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn locked<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().expect("no test panics while holding it")
}

#[async_trait]
impl Model for ScriptedModel {
    async fn ready(&self) -> Result<(), ModelError> {
        self.probes.fetch_add(1, Ordering::SeqCst);
        match self.off.load(Ordering::SeqCst) {
            true => Err(ModelError::Unreachable),
            false => Ok(()),
        }
    }

    async fn load(&self) -> Result<(), ModelError> {
        self.loads.fetch_add(1, Ordering::SeqCst);
        if self.stuck {
            pending::<()>().await;
        }
        if self.missing {
            return Err(NOT_HELD);
        }
        Ok(())
    }

    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        locked(&self.asked).push(prompt.clone());
        let _open = Open::of(&self.open);
        if self.missing {
            return Err(NOT_HELD);
        }
        self.released().await;
        if let Some(reply) = self.checked(prompt) {
            return Ok(completion(reply));
        }
        let next = locked(&self.replies).pop_front();
        if next.is_none() && self.silent {
            pending::<()>().await;
        }
        let reply = next.expect("no reply was scripted for this call");
        let reply = reply?;
        if let Some(written) = &self.written {
            locked(written).push(reply.clone());
        }
        Ok(completion(reply))
    }
}

fn completion(json: String) -> Completion {
    Completion {
        json,
        model: "scripted".into(),
        usage: Usage::default(),
    }
}
