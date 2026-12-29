use contract::{ChoiceContent, ClozeContent, Content, TypedContent};
use pinned::{pinned, refusal};

const CHOICE: &str = r#"{"prompt":"p","options":["a","b"],"right":1}"#;
const CLOZE: &str = r#"{"before":"a","after":"b","accepted":["c"],"wrong":[]}"#;
const TYPED: &str = r#"{"prompt":"p","accepted":["c"],"wrong":["d"]}"#;

fn choice() -> ChoiceContent {
    ChoiceContent {
        prompt: "p".into(),
        options: vec!["a".into(), "b".into()],
        right: 1,
    }
}

fn cloze() -> ClozeContent {
    ClozeContent {
        before: "a".into(),
        after: "b".into(),
        accepted: vec!["c".into()],
        wrong: Vec::new(),
    }
}

fn typed() -> TypedContent {
    TypedContent {
        prompt: "p".into(),
        accepted: vec!["c".into()],
        wrong: vec!["d".into()],
    }
}

fn tagged(format: &str, content: &str) -> String {
    content.replacen('{', &format!(r#"{{"format":"{format}","#), 1)
}

#[test]
fn the_content_of_each_format_is_pinned() {
    pinned(choice(), CHOICE);
    pinned(cloze(), CLOZE);
    pinned(typed(), TYPED);
}

#[test]
fn content_is_tagged_with_its_format() {
    pinned(Content::Choice(choice()), &tagged("choice", CHOICE));
    pinned(Content::Cloze(cloze()), &tagged("cloze", CLOZE));
    pinned(Content::Typed(typed()), &tagged("typed", TYPED));
}

fn with_extra(json: &str) -> String {
    json.replacen('{', r#"{"extra":1,"#, 1)
}

#[test]
fn content_refuses_a_field_it_does_not_know() {
    let refused = [
        refusal::<ChoiceContent>(&with_extra(CHOICE)),
        refusal::<ClozeContent>(&with_extra(CLOZE)),
        refusal::<TypedContent>(&with_extra(TYPED)),
        refusal::<Content>(&with_extra(&tagged("choice", CHOICE))),
        refusal::<Content>(&with_extra(&tagged("cloze", CLOZE))),
        refusal::<Content>(&with_extra(&tagged("typed", TYPED))),
    ];
    for message in refused {
        assert!(message.contains("unknown field"), "{message}");
    }
}

#[test]
fn content_without_a_known_format_is_refused() {
    assert!(refusal::<Content>(CHOICE).contains("format"));
    assert!(refusal::<Content>(&tagged("essay", CHOICE)).contains("unknown variant"));
}
