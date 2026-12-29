use contract::{Content, TypedContent};
use ui::Intent;

fn content(prompt: &str) -> Content {
    Content::Typed(TypedContent {
        prompt: prompt.to_owned(),
        accepted: vec!["a".to_owned()],
        wrong: Vec::new(),
    })
}

#[test]
fn the_same_question_keeps_its_id_and_a_changed_one_gets_a_new_one() {
    let mut intent = Intent::default();
    let first = intent.id_for(&content("one"));

    assert_eq!(intent.id_for(&content("one")), first);
    assert_ne!(intent.id_for(&content("two")), first);
}
