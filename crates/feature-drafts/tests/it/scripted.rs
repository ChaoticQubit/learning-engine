use std::sync::Arc;

use contract::{CharRange, Content, PageIndex, QuestionKind, Quote, TypedContent, Wanted};
use feature_drafts::{Book, Draft, Drafts, DraftsError, Form, Material};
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
        "kind": "short",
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
    Arc::new(ScriptedModel::saying(replies).agreeing())
}

/// `passage` with nothing around it, marked as a whole.
pub(crate) fn material(passage: &Quote) -> Material {
    Material {
        passage: passage.clone(),
        marked: passage.text.clone(),
        before: String::new(),
        after: String::new(),
        title: String::new(),
        section: None,
    }
}

pub(crate) const EVERY_FORM: [Form; 5] = [
    Form::Choice,
    Form::Truth,
    Form::Gap,
    Form::Short,
    Form::Words,
];

/// Everything one wish brings about `passage`, with a coin that shows the true
/// statement.
pub(crate) async fn drafted(
    model: &Arc<ScriptedModel>,
    passage: &Quote,
    wanted: Wanted,
) -> Result<Vec<Draft>, DraftsError> {
    let mut made = Vec::new();
    let drafts = Drafts::new(model.clone(), Arc::new(|| true));
    let book = Book { questions: &[] };
    let material = material(passage);
    drafts.propose(&material, wanted, book, &mut made).await?;
    Ok(made)
}

pub(crate) fn contents(made: Vec<Draft>) -> Vec<Content> {
    made.into_iter().map(|draft| draft.content).collect()
}

pub(crate) type Said = Result<String, ModelError>;

pub(crate) fn said(reply: Value) -> Said {
    Ok(reply.to_string())
}

/// What the second look says of a question with no fault.
pub(crate) fn faultless() -> Said {
    said(json!({"why": "", "fault": "none"}))
}

/// A typed question that the book holds.
pub(crate) fn held(prompt: &str, answer: &str) -> Content {
    Content::Typed(TypedContent {
        prompt: prompt.into(),
        accepted: vec![answer.into()],
        wrong: Vec::new(),
    })
}
