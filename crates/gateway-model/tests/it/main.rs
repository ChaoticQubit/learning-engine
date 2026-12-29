use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use gateway_model::{
    Completion, Field, Fields, Items, Leeway, Model, ModelError, Prompt, PromptError, Shape, Usage,
    Words,
};
use registry::{OptionId, Registry};
use testkit::run;

const MARKER: &str = "zyzzyva";

struct Fixed;

#[async_trait]
impl Model for Fixed {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        Ok(Completion {
            json: format!("{{\"word\":\"{}\"}}", prompt.input()),
            model: "fixed".into(),
            usage: Usage {
                input: Some(prompt.most_tokens()),
                output: None,
            },
        })
    }
}

fn answer() -> Shape {
    let words = Words::new(vec![MARKER.into()]).expect("one word");
    let fields = Fields::new(vec![field("word", Shape::OneOf(words))]);
    Shape::Object(fields.expect("one field"))
}

fn prompt() -> Prompt {
    let rules = format!("Pick {MARKER}");
    Prompt::new(rules, MARKER.into(), answer(), 64).expect("a valid prompt")
}

fn assert_unmarked(refusal: PromptError) {
    let shown = format!("{refusal} {refusal:?}");
    assert!(!shown.contains(MARKER), "{shown}");
}

#[test]
fn a_prompt_keeps_what_it_was_given() {
    let prompt = prompt();
    assert_eq!(prompt.rules(), "Pick zyzzyva");
    assert_eq!(prompt.input(), MARKER);
    assert_eq!(prompt.shape(), &answer());
    assert_eq!(prompt.most_tokens(), 64);
}

#[test]
fn an_invalid_prompt_is_refused() {
    let cases = [
        (" \n", MARKER, answer(), 1, PromptError::Blank("rules")),
        (MARKER, "\t ", answer(), 1, PromptError::Blank("input")),
        (MARKER, MARKER, Shape::Text, 1, PromptError::NotAnObject),
        (MARKER, MARKER, answer(), 0, PromptError::NoTokens),
    ];
    for (rules, input, shape, most_tokens, refusal) in cases {
        let made = Prompt::new(rules.into(), input.into(), shape, most_tokens);
        assert_eq!(made.unwrap_err(), refusal);
        assert_unmarked(refusal);
    }
}

#[test]
fn only_a_passing_failure_can_be_retried() {
    let wait = Some(Duration::from_secs(3));
    let cases = [
        (ModelError::Refused, false),
        (ModelError::CutOff, false),
        (ModelError::BadReply, true),
        (ModelError::Busy { wait }, true),
        (ModelError::Busy { wait: None }, true),
        (ModelError::Unreachable, true),
        (ModelError::KeyRefused, false),
        (ModelError::NoCredit, false),
        (ModelError::Rejected { status: Some(400) }, false),
        (ModelError::Rejected { status: None }, false),
    ];
    for (error, retry) in cases {
        assert_eq!(error.can_retry(), retry, "{error:?}");
        let error: &dyn std::error::Error = &error;
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn debug_output_gives_lengths_and_no_text() {
    let prompt = prompt();
    let reply = run(Fixed.complete(&prompt)).unwrap();
    let shown = format!("{prompt:?} {reply:?}");
    assert!(!shown.contains(MARKER), "{shown}");
    assert!(shown.contains("input_bytes: 7"), "{shown}");
    assert!(shown.contains("json_bytes: 18"), "{shown}");
}

#[test]
fn a_model_plugs_into_a_registry() {
    let id: OptionId = "fixed".parse().unwrap();
    let mut models: Registry<dyn Model> = Registry::new();
    let model: Arc<dyn Model> = Arc::new(Fixed);
    models.plug(id.clone(), model).unwrap();
    models.choose(&id).unwrap();
    let (_, chosen) = models.current().unwrap();
    let reply = run(chosen.complete(&prompt())).unwrap();
    assert_eq!(reply.json, "{\"word\":\"zyzzyva\"}");
    assert_eq!(reply.usage.input, Some(64));
}

fn field(name: &str, shape: Shape) -> Field {
    Field {
        name: name.into(),
        note: MARKER.into(),
        shape,
    }
}

fn words(all: &[&str]) -> Result<Words, PromptError> {
    Words::new(all.iter().map(ToString::to_string).collect())
}

fn object(names: &[&str]) -> Result<Fields, PromptError> {
    let fields = names.iter().map(|name| field(name, Shape::Whole));
    Fields::new(fields.collect())
}

fn lists(levels: usize) -> Result<Shape, PromptError> {
    (0..levels).try_fold(Shape::Text, |inner, _| Ok(Shape::List(Items::new(inner)?)))
}

#[test]
fn an_invalid_shape_is_refused() {
    let bad_names = ["", "1a", "_a", "aB", "a-b", "é"];
    for name in bad_names {
        assert_eq!(object(&[name]), Err(PromptError::BadName), "{name:?}");
    }
    let cases = [
        (
            object(&[]).map(drop),
            PromptError::Empty("the list of fields"),
        ),
        (
            object(&[MARKER, MARKER]).map(drop),
            PromptError::Repeated("a field name"),
        ),
        (
            words(&[]).map(drop),
            PromptError::Empty("the list of words"),
        ),
        (words(&["a", " "]).map(drop), PromptError::Blank("a word")),
        (
            words(&[MARKER, MARKER]).map(drop),
            PromptError::Repeated("a word"),
        ),
    ];
    for (made, refusal) in cases {
        assert_eq!(made, Err(refusal));
        assert_unmarked(refusal);
    }
}

#[test]
fn a_valid_shape_keeps_its_parts() {
    let fields = object(&["a", "b_2"]).unwrap();
    assert_eq!(fields.as_slice()[1].name, "b_2");
    assert_eq!(words(&["yes", "no"]).unwrap().as_slice(), ["yes", "no"]);
    assert_eq!(Items::new(Shape::Whole).unwrap().shape(), &Shape::Whole);
}

#[test]
fn five_levels_pass_and_six_fail() {
    let deepest = lists(5).unwrap();
    assert_eq!(lists(6), Err(PromptError::TooDeep));
    assert_eq!(Items::new(deepest.clone()), Err(PromptError::TooDeep));
    let too_deep = Fields::new(vec![field("a", Shape::Text), field("b", deepest)]);
    assert_eq!(too_deep, Err(PromptError::TooDeep));
    let fits = Fields::new(vec![field("a", lists(4).unwrap())]).unwrap();
    assert_eq!(Items::new(Shape::Object(fits)), Err(PromptError::TooDeep));
}

#[test]
fn a_prompt_asks_for_thought_unless_it_is_made_quick() {
    let fields = Fields::new(vec![Field {
        name: "a".into(),
        note: "a".into(),
        shape: Shape::Text,
    }]);
    let shape = Shape::Object(fields.expect("a good shape"));
    let prompt = Prompt::new("r".into(), "i".into(), shape, 1).expect("a good prompt");
    assert!(!prompt.is_quick() && prompt.leeway() == Leeway::Usual);
    let asked = prompt.quickly().closely();
    assert!(asked.is_quick() && asked.leeway() == Leeway::Little);
}
