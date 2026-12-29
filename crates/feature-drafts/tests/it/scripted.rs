use std::sync::Arc;

use contract::{CharRange, Content, PageIndex, QuestionKind, Quote, Wanted};
use feature_drafts::{Draft, Drafts, DraftsError};
use gateway_model::ModelError;
use serde_json::{Value, json};
use testkit::ScriptedModel;

pub(crate) const PASSAGE: &str = "Habit is thus the enormous fly-wheel of soci-\nety, its most precious conser-\nvative agent. It alone is what keeps us all within the bounds of ordinance, and saves the children of fortune from the envious uprisings of the poor.";

pub(crate) fn reply(questions: &[Value]) -> Result<String, ModelError> {
    Ok(json!({ "questions": questions }).to_string())
}

pub(crate) fn typed(question: &str, answer: &str) -> Value {
    json!({
        "proof": "the enormous fly-wheel of society",
        "kind": "typed",
        "question": question,
        "answer": answer,
        "wrong": ["a brake"],
    })
}

pub(crate) fn good() -> Value {
    typed("What does James call the fly-wheel of society?", "Habit")
}

pub(crate) fn quote(text: &str) -> Quote {
    Quote {
        text: text.into(),
        page: PageIndex::new(0),
        range: CharRange::new(0, 10).expect("a range"),
        boxes: Vec::new(),
    }
}

pub(crate) fn wish(count: u8) -> Wanted {
    let kinds = vec![
        QuestionKind::Typed,
        QuestionKind::Blank,
        QuestionKind::Choice,
    ];
    Wanted::new(kinds, count).expect("a fair wish")
}

pub(crate) fn scripted(
    replies: impl IntoIterator<Item = Result<String, ModelError>>,
) -> Arc<ScriptedModel> {
    Arc::new(ScriptedModel::saying(replies))
}

/// Everything one wish brings about `passage`.
pub(crate) async fn drafted(
    model: &Arc<ScriptedModel>,
    passage: &Quote,
    wanted: Wanted,
) -> Result<Vec<Draft>, DraftsError> {
    let mut made = Vec::new();
    let drafts = Drafts::new(model.clone());
    drafts.propose(passage, wanted, &mut made).await?;
    Ok(made)
}

pub(crate) fn contents(made: Vec<Draft>) -> Vec<Content> {
    made.into_iter().map(|draft| draft.content).collect()
}
