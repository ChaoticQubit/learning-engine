use contract::MarkQuestionsState as State;
use engine::{ModelError, Ran};

use crate::mark_app::App;
use crate::mark_replies::{agreeing, good};

/// Each way a model that is there fails to answer.
const FAILING: [ModelError; 4] = [
    ModelError::Busy { wait: None },
    ModelError::Rejected { status: Some(500) },
    ModelError::KeyRefused,
    ModelError::NoCredit,
];

#[tokio::test]
async fn a_failing_model_leaves_the_mark_open_until_the_attempts_are_used() {
    for failure in FAILING {
        let [first, second, third] = good();
        let failed = || Err(failure);
        let replies = [first, failed(), failed(), failed(), second, third];
        let app = App::new(&agreeing(replies)).await;
        app.start().await;
        for state in [State::Waiting, State::Waiting, State::Failed] {
            assert!(matches!(app.run().await, Ran::Failed(_)), "{failure}");
            let stands = app.progress().await;
            assert_eq!(stands.state, state, "{failure}");
            assert!(stands.failure.is_some(), "{failure}");
            assert_eq!(app.counts().await, [1, 1, 0], "{failure}");
            app.pass(30_000);
        }
        assert_eq!(app.run().await, Ran::Nothing);
        app.start().await;
        app.finishes([2, 2, 2, 0]).await;
    }
}

#[tokio::test]
async fn a_mark_the_model_failed_at_is_written_on_the_next_attempt() {
    let [first, second, third] = good();
    let busy = Err(ModelError::Busy { wait: None });
    let replies = [first, busy, second, third];
    let app = App::new(&agreeing(replies)).await;
    app.start().await;
    assert!(matches!(app.run().await, Ran::Failed(_)));
    app.pass(30_000);
    app.finishes([3, 3, 3, 0]).await;
}
