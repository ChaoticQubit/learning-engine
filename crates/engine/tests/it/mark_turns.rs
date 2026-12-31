use std::sync::Arc;
use std::time::Duration;

use contract::{CharRange, DraftsRequest, MarkQuestionsState as State, PageIndex};
use contract::{QuestionKind, Wanted};
use testkit::ScriptedModel;
use testkit::samples::scope;
use tokio::time::sleep;

use crate::mark_app::App;
use crate::mark_replies::{asked, good, held};

fn wish() -> DraftsRequest {
    DraftsRequest {
        page: PageIndex::new(0),
        range: CharRange::new(0, 34).expect("a range"),
        wanted: Wanted::new(vec![QuestionKind::Typed], 1).expect("a fair wish"),
    }
}

#[tokio::test]
async fn the_next_mark_waits_while_the_learner_asks_for_questions() {
    let model = Arc::new(ScriptedModel::saying(good()).agreeing());
    let app = App::new(&model).await;
    app.start().await;
    let (drafts, learner) = (app.engine.drafts(), scope(1));
    let writing = drafts.write(&learner, app.made.book, wish()).await;
    let writing = writing.expect("the turn of the learner");
    let finish = async {
        sleep(Duration::from_millis(600)).await;
        assert_eq!(model.calls(), 0);
        assert_eq!(app.progress().await.state, State::Waiting);
        drop(writing);
    };
    tokio::join!(app.finishes([3, 3, 3, 0]), finish);
}

#[tokio::test]
async fn the_learner_is_not_refused_while_a_mark_is_written() {
    let (model, app) = held().await;
    let (drafts, learner) = (app.engine.drafts(), scope(1));
    let between = async {
        asked(&model).await;
        assert_eq!(app.progress().await.state, State::Writing);
        let writing = drafts.write(&learner, app.made.book, wish()).await;
        assert!(writing.is_ok());
        drop(writing);
        model.release();
    };
    tokio::join!(app.finishes([3, 3, 3, 0]), between);
}
