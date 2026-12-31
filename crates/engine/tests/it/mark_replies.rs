use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use contract::{MarkQuestionsState, MarkState};
use engine::{ModelError, Ran};
use serde_json::json;
use testkit::ScriptedModel;
use testkit::samples::scope;
use tokio::time::{sleep, timeout};

use crate::mark_app::{App, far};

pub(crate) type Reply = Result<String, ModelError>;

fn one(kind: &str, question: &str, proof: &str, answer: &str) -> Reply {
    let question = json!({"proof": proof, "kind": kind, "question": question,
        "answer": answer, "wrong": []});
    Ok(json!({ "questions": [question] }).to_string())
}

/// A good question about each of the three marks.
pub(crate) fn good() -> [Reply; 3] {
    [
        one(
            "short",
            "What is the fly-wheel of society?",
            "Habit is the fly-wheel of society",
            "Habit",
        ),
        one(
            "short",
            "What happens to a memory that nobody repeats?",
            "Memory fades without any repetition",
            "It fades",
        ),
        one(
            "own_words",
            "Why does sleeping after study help a learner?",
            "Sleep stores what was learned during the day",
            "Because sleep stores all that a person learned",
        ),
    ]
}

pub(crate) fn nothing() -> Reply {
    Ok(r#"{"questions":[]}"#.to_owned())
}

/// A model that agrees to every check of what it writes.
pub(crate) fn agreeing(replies: impl IntoIterator<Item = Reply>) -> Arc<ScriptedModel> {
    Arc::new(ScriptedModel::saying(replies).agreeing())
}

/// Every call of one try for a mark, none of which brings a question.
pub(crate) fn unanswered() -> [Reply; 3] {
    [nothing(), nothing(), nothing()]
}

/// What the model says when no try for the first mark brings a question:
/// `first` for that mark, a question for each of the others, then `then`.
pub(crate) fn but_the_first(
    first: [Reply; 3],
    then: impl IntoIterator<Item = Reply>,
) -> Vec<Reply> {
    let [_, second, third] = good();
    let all = first.into_iter().chain([second, third]);
    all.chain(then).collect()
}

/// A book whose first wish, answered by `replies`, is done with these counts.
pub(crate) async fn wished(replies: Vec<Reply>, counts: [u32; 4]) -> App {
    let app = App::new(&agreeing(replies)).await;
    app.start().await;
    app.finishes(counts).await;
    app
}

impl App {
    /// The marks settled, their questions and the marks without one.
    pub(crate) async fn counts(&self) -> [u32; 3] {
        let stands = self.progress().await;
        [stands.marks_done, stands.questions, stands.without]
    }

    /// The writing is cut off while the model is silent.
    pub(crate) async fn is_cut(&self) {
        let cut = timeout(Duration::from_secs(2), self.writer().write_next()).await;
        assert!(cut.is_err());
    }

    /// The writing is done, and the first mark is removed while `model` is
    /// asked.
    pub(crate) async fn runs_while_the_first_is_removed(&self, model: &ScriptedModel) {
        let videos = self.engine.videos().expect("switched on");
        let learner = scope(1);
        let remove = async {
            asked(model).await;
            let removed = videos.set_mark(&learner, self.made.marks[0], MarkState::Removed);
            removed.await.expect("removed");
            model.release();
        };
        let (ran, ()) = tokio::join!(self.run(), remove);
        assert_eq!(ran, Ran::Done);
    }

    /// The program stops and starts again on the same data.
    pub(crate) async fn restart(&mut self, model: &Arc<ScriptedModel>) {
        self.engine = Self::open(&self.dir, &self.clock, model);
        let videos = self.engine.videos().expect("switched on");
        videos.take_over().await.expect("taken over");
    }

    pub(crate) async fn run(&self) -> Ran {
        self.writer().write_next().await.expect("a turn of writing")
    }

    pub(crate) fn pass(&self, millis: i64) {
        self.clock.0.fetch_add(millis, Ordering::SeqCst);
    }

    /// A wish of the learner that ends with a question for every mark.
    pub(crate) async fn goes_on(&self) {
        self.start().await;
        assert_eq!(self.run().await, Ran::Done);
        assert_eq!(self.named().await, [1, 1, 1]);
    }

    /// Nothing is tried again by itself, and a new wish takes what is left.
    pub(crate) async fn asks_again(&self, counts: [u32; 4]) {
        assert_eq!(self.run().await, Ran::Nothing);
        self.start().await;
        self.finishes(counts).await;
    }

    /// The wish is run to its end, with these counts then.
    pub(crate) async fn finishes(&self, counts: [u32; 4]) {
        assert_eq!(self.run().await, Ran::Done);
        let done = far(MarkQuestionsState::Done, counts);
        assert_eq!(self.progress().await, done);
    }

    /// How many questions name each of the marks.
    pub(crate) async fn named(&self) -> Vec<usize> {
        let questions = self.made.questions().await;
        let of = |mark| {
            questions
                .iter()
                .filter(|one| one.mark == Some(mark))
                .count()
        };
        self.made.marks.iter().map(|&mark| of(mark)).collect()
    }
}

/// Waits until `model` is being asked.
pub(crate) async fn asked(model: &ScriptedModel) {
    while model.open() == 0 {
        sleep(Duration::from_millis(5)).await;
    }
}

/// A started wish whose model answers only once it is released.
pub(crate) async fn held() -> (Arc<ScriptedModel>, App) {
    let model = Arc::new(ScriptedModel::held(good()).agreeing());
    let app = App::new(&model).await;
    app.start().await;
    (model, app)
}
