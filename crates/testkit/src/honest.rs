use gateway_model::{Prompt, Shape};
use serde_json::{Value, json};

/// What a checker that agrees with the writer replies: no fault, and the key
/// of the question in `written` that the prompt shows. `None` for a prompt
/// that asks for questions.
pub fn agreeing(prompt: &Prompt, written: &[String]) -> Option<String> {
    let fields = names(prompt.shape());
    let asks = |name: &str| fields.iter().any(|field| field == name);
    if asks("questions") {
        return None;
    }
    if asks("fault") {
        return Some(json!({"why": "", "fault": "none"}).to_string());
    }
    let key = written.iter().rev().find_map(|reply| key(prompt, reply));
    let (answer, holds) = key.unwrap_or_default();
    let verdict = match (asks("option"), words_of(prompt.shape(), "verdict")) {
        (true, _) => return Some(json!({"why": "", "option": answer}).to_string()),
        (false, Some(words)) if words.iter().any(|word| word == "stated") => {
            if holds {
                "stated"
            } else {
                "contradicted"
            }
        }
        _ => "yes",
    };
    let reply = json!({"why": "", "answer": answer, "stated": "yes", "verdict": verdict});
    Some(reply.to_string())
}

fn names(shape: &Shape) -> Vec<String> {
    let Shape::Object(fields) = shape else {
        return Vec::new();
    };
    let fields = fields.as_slice().iter();
    fields.map(|field| field.name.clone()).collect()
}

fn words_of<'a>(shape: &'a Shape, name: &str) -> Option<&'a [String]> {
    let Shape::Object(fields) = shape else {
        return None;
    };
    let field = fields.as_slice().iter().find(|one| one.name == name)?;
    match &field.shape {
        Shape::OneOf(words) => Some(words.as_slice()),
        _ => None,
    }
}

/// The answer of the question of `reply` that the prompt shows, and whether
/// what it shows is that answer itself, as for a true statement.
fn key(prompt: &Prompt, reply: &str) -> Option<(String, bool)> {
    let reply: Value = serde_json::from_str(reply).ok()?;
    let shows = |text: &str| prompt.input().contains(text.trim());
    reply["questions"].as_array()?.iter().find_map(|proposed| {
        let question = proposed["question"].as_str()?;
        let answer = proposed["answer"].as_str()?;
        let truth = proposed["kind"] == "true_false";
        let holds = truth && shows(answer);
        let shown = holds || shows(question);
        shown.then(|| (answer.to_owned(), holds))
    })
}
