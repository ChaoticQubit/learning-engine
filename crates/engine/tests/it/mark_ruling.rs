use std::sync::Arc;
use std::time::Duration;

use contract::{Grade, MarkQuestionsState as State};
use serde_json::json;
use testkit::ScriptedModel;
use testkit::samples::{id, scope};
use tokio::time::sleep;

use crate::mark_app::App;
use crate::mark_replies::{asked, good};
use crate::{book_with_question, reply};

#[tokio::test]
async fn the_next_mark_waits_while_an_answer_is_being_judged() {
    let writing = Arc::new(ScriptedModel::saying(good()).agreeing());
    let verdict = json!({"reason": "You said why.", "verdict": "right"});
    let judging = Arc::new(ScriptedModel::held([Ok(verdict.to_string())]));
    let mut app = App::new(&writing).await;
    app.engine = App::open(&app.dir, &app.clock, &writing).with_judge(judging.clone());
    let (engine, learner) = (&app.engine, scope(1));
    let (_, question) = book_with_question(engine, &learner).await;
    let said = reply(6, question, "Lyon");
    let verdict = engine.study().answer(&learner, &said).await;
    assert_eq!(verdict.expect("a verdict").grade, Grade::Unsure);
    app.start().await;
    let study = app.engine.study();
    let ruled = study.ask_judge(&learner, question, id(6));
    let writes = async {
        asked(&judging).await;
        app.finishes([3, 3, 3, 0]).await;
    };
    let release = async {
        asked(&judging).await;
        sleep(Duration::from_millis(600)).await;
        assert_eq!(writing.calls(), 0);
        assert_eq!(app.progress().await.state, State::Waiting);
        judging.release();
    };
    let (ruled, (), ()) = tokio::join!(ruled, writes, release);
    assert_eq!(ruled.expect("ruled").grade, Grade::Good);
}
