use std::sync::Arc;

use feature_drafts::{Book, Draft, Drafts, DraftsError, Hand};
use gateway_model::ModelError;
use testkit::ScriptedModel;

use crate::scripted::{PASSAGE, good, material, quote, reply, scripted, typed, wish};

/// Notes how many calls the model had when each draft was handed over.
struct Watching {
    model: Arc<ScriptedModel>,
    calls: Vec<usize>,
}

impl Hand for Watching {
    fn hand(&mut self, _draft: Draft) {
        self.calls.push(self.model.calls());
    }
}

/// How a wish for two that is handed over ends, and when each draft came.
async fn handed(model: Arc<ScriptedModel>) -> (Vec<usize>, Result<(), DraftsError>) {
    let drafts = Drafts::new(model.clone(), Arc::new(|| true));
    let mut to = Watching {
        model,
        calls: Vec::new(),
    };
    let book = Book { questions: &[] };
    let material = material(&quote(PASSAGE));
    let done = drafts.write(&material, wish(2), book, &mut to).await;
    (to.calls, done)
}

#[tokio::test]
async fn a_draft_is_handed_over_before_the_next_one_is_checked() {
    let second = typed(
        "Whom does habit save from the poor?",
        "The children of fortune",
    );
    let (calls, done) = handed(scripted([reply(&[good(), second])])).await;
    assert_eq!(done, Ok(()));
    assert_eq!(calls, [3, 5]);
}

#[tokio::test]
async fn a_later_failure_is_told_after_what_was_handed_over() {
    let failure = Err(ModelError::Unreachable);
    let (calls, done) = handed(scripted([reply(&[good()]), failure])).await;
    assert_eq!(calls, [3]);
    assert_eq!(done, Err(DraftsError::Model(ModelError::Unreachable)));
}
