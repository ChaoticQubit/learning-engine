use std::sync::Arc;

use contract::{Content, TypedContent};
use feature_drafts::{Book, Drafts, DraftsError};
use gateway_model::{Leeway, ModelError, Shape};
use serde_json::{Value, json};
use testkit::ScriptedModel;

use crate::scripted::{PASSAGE, material, quote, reply, typed, wish};

type Said = Result<String, ModelError>;

fn said(reply: Value) -> Said {
    Ok(reply.to_string())
}

fn faultless() -> Said {
    said(json!({"why": "", "fault": "none"}))
}

fn answering(answer: &str) -> Said {
    said(json!({"why": "", "answer": answer, "stated": "yes"}))
}

fn written(question: Value) -> Said {
    reply(&[question])
}

fn fly_wheel() -> Value {
    typed("What does James call the fly-wheel of society?", "Habit")
}

/// How many questions one wish for one makes from `replies`, with nothing
/// written after them, and the model that was asked.
async fn made(replies: Vec<Said>, book: &[Content]) -> (usize, Arc<ScriptedModel>) {
    let empty = || reply(&[]);
    let replies = replies.into_iter().chain([empty(), empty()]);
    let model = Arc::new(ScriptedModel::saying(replies));
    let (made, done) = wished(&model, book).await;
    done.expect("the model answers");
    (made, model)
}

/// What one wish for one question brings about the passage.
async fn wished(model: &Arc<ScriptedModel>, book: &[Content]) -> (usize, Result<(), DraftsError>) {
    let drafts = Drafts::new(model.clone(), Arc::new(|| true));
    let mut made = Vec::new();
    let material = material(&quote(PASSAGE));
    let book = Book { questions: book };
    let done = drafts.propose(&material, wish(1), book, &mut made).await;
    (made.len(), done)
}

async fn kept(replies: Vec<Said>) -> usize {
    made(replies, &[]).await.0
}

#[tokio::test]
async fn a_question_comes_back_after_both_checks() {
    let replies = vec![written(fly_wheel()), faultless(), answering("habit")];
    let (kept, model) = made(replies, &[]).await;
    assert_eq!(kept, 1);
    assert_eq!(model.calls(), 3);
    let asked = model.asked();
    assert!(asked[1..].iter().all(|one| one.leeway() == Leeway::None));
    assert!(asked[1].input().contains("<<<PAGE-ANSWER\nHabit\n"));
}

#[tokio::test]
async fn the_key_check_reads_the_passage_and_not_the_key() {
    let question = typed("What keeps a society going on as before?", "Custom");
    let replies = vec![written(question), faultless(), answering("Custom")];
    let (_, model) = made(replies, &[]).await;
    let key = &model.asked()[2];
    assert!(key.input().contains("the bounds of ordinance"));
    assert!(!key.input().contains("Custom") && !key.rules().contains("Custom"));
}

#[tokio::test]
async fn a_fault_the_second_look_names_drops_the_question() {
    for fault in ["unnamed", "any_example", "vague", "asks_about_the_book"] {
        let named = said(json!({"why": "", "fault": fault}));
        assert_eq!(kept(vec![written(fly_wheel()), named]).await, 0, "{fault}");
    }
}

#[tokio::test]
async fn a_key_the_model_does_not_come_to_drops_the_question() {
    for other in ["ordinance", "", "no idea"] {
        let replies = vec![written(fly_wheel()), faultless(), answering(other)];
        assert_eq!(kept(replies).await, 0, "{other:?}");
    }
    for near in ["habit.", "It is habit"] {
        let replies = vec![written(fly_wheel()), faultless(), answering(near)];
        assert_eq!(kept(replies).await, 1, "{near:?}");
    }
}

#[tokio::test]
async fn a_key_that_differs_in_a_sign_drops_the_question() {
    for (key, other, keeps) in [
        ("4", "-4", 0),
        ("-4", "4", 0),
        ("x + y", "x - y", 0),
        ("15", "1.5", 0),
        ("y", "x + y", 0),
        ("x + y", "X+Y", 1),
        ("-4", "-4.", 1),
        ("fly-wheel", "a fly wheel", 1),
    ] {
        let question = typed("What keeps us all in bounds?", key);
        let replies = vec![written(question), faultless(), answering(other)];
        assert_eq!(kept(replies).await, keeps, "{other} for {key}");
    }
}

#[tokio::test]
async fn a_choice_needs_the_right_option_and_a_settled_one() {
    let choice = json!({
        "proof": "the enormous fly-wheel of society",
        "kind": "single_choice",
        "question": "What is the fly-wheel of society?",
        "answer": "Habit",
        "wrong": ["Law", "War"],
    });
    for (option, expected) in [("Habit", 1), ("Law", 0), ("not settled", 0)] {
        let picked = said(json!({"why": "", "option": option}));
        let replies = vec![written(choice.clone()), faultless(), picked];
        assert_eq!(kept(replies).await, expected, "{option}");
    }
}

#[tokio::test]
async fn a_statement_must_be_stated_or_contradicted_as_the_coin_fell() {
    let truth = json!({
        "proof": "keeps us all within the bounds of ordinance",
        "kind": "true_false",
        "question": "Habit frees us from the bounds of ordinance.",
        "answer": "Habit keeps us within the bounds of ordinance.",
        "wrong": [],
    });
    for (verdict, expected) in [("stated", 1), ("contradicted", 0), ("neither", 0)] {
        let judged = said(json!({"why": "", "verdict": verdict}));
        let replies = vec![written(truth.clone()), faultless(), judged];
        assert_eq!(kept(replies).await, expected, "{verdict}");
    }
}

#[tokio::test]
async fn a_gap_needs_its_word_and_a_sentence_that_is_stated_so() {
    let gap = json!({
        "proof": "keeps us all within the bounds of ordinance",
        "kind": "blank",
        "question": "Habit keeps us within the bounds of ___.",
        "answer": "ordinance",
        "wrong": [],
    });
    let cases = [
        ("ordinance", "yes", 1),
        ("ordinance", "no", 0),
        ("reason", "yes", 0),
    ];
    for (answer, stated, expected) in cases {
        let filled = said(json!({"why": "", "answer": answer, "stated": stated}));
        let replies = vec![written(gap.clone()), faultless(), filled];
        assert_eq!(kept(replies).await, expected, "{answer} {stated}");
    }
}

#[tokio::test]
async fn an_answer_in_own_words_is_shown_and_has_to_be_borne_out() {
    let why = "Because it saves the fortunate from the uprisings of the poor.";
    let question = typed("Why does habit protect the fortunate?", why);
    for (verdict, expected) in [("yes", 1), ("partly", 0), ("no", 0)] {
        let judged = said(json!({"why": "", "verdict": verdict}));
        let replies = vec![written(question.clone()), faultless(), judged];
        let (kept, model) = made(replies, &[]).await;
        assert_eq!(kept, expected, "{verdict}");
        assert!(model.asked()[2].input().contains(why));
    }
}

#[tokio::test]
async fn a_check_that_gives_no_usable_reply_drops_the_question() {
    for bad in [
        ModelError::BadReply,
        ModelError::CutOff,
        ModelError::Refused,
    ] {
        let look = vec![written(fly_wheel()), Err(bad)];
        assert_eq!(kept(look).await, 0, "{bad}");
        let key = vec![written(fly_wheel()), faultless(), Err(bad)];
        assert_eq!(kept(key).await, 0, "{bad}");
    }
    let garbled = vec![written(fly_wheel()), Ok("none".to_owned())];
    assert_eq!(kept(garbled).await, 0);
}

#[tokio::test]
async fn a_model_that_fails_in_a_check_is_an_error_when_nothing_is_there() {
    let gone = Err(ModelError::Unreachable);
    let model = Arc::new(ScriptedModel::saying([written(fly_wheel()), gone]));
    let (_, done) = wished(&model, &[]).await;
    assert_eq!(done, Err(DraftsError::Model(ModelError::Unreachable)));
}

fn held(prompt: &str, answer: &str) -> Content {
    Content::Typed(TypedContent {
        prompt: prompt.into(),
        accepted: vec![answer.into()],
        wrong: Vec::new(),
    })
}

#[tokio::test]
async fn a_question_the_book_has_already_is_not_checked_again() {
    let same_answer = [held("Which force steadies a nation?", "habit")];
    let same_words = [held("What does James call society's fly-wheel?", "Custom")];
    for book in [same_answer, same_words] {
        let (kept, model) = made(vec![written(fly_wheel())], &book).await;
        assert_eq!(kept, 0, "{book:?}");
        let shapes = format!(
            "{:?}",
            model
                .asked()
                .iter()
                .map(|one| one.shape())
                .collect::<Vec<&Shape>>()
        );
        assert!(!shapes.contains("fault"), "{shapes}");
    }
}
