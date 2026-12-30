use contract::{ClozeContent, Content};

const GAP: &str = "___";

/// A question as the learner reads it, without its key.
pub(crate) fn shown(content: &Content) -> String {
    match content {
        Content::Choice(choice) => {
            let options = choice.options.join(" | ");
            format!("{}\nOptions: {options}", choice.prompt)
        }
        Content::Cloze(cloze) => sentence(cloze),
        Content::Typed(typed) => typed.prompt.clone(),
    }
}

/// What a question asks, without its options.
pub(crate) fn stem(content: &Content) -> String {
    match content {
        Content::Choice(choice) => choice.prompt.clone(),
        Content::Cloze(cloze) => sentence(cloze),
        Content::Typed(typed) => typed.prompt.clone(),
    }
}

/// The answer the question is stored with.
pub(crate) fn solution(content: &Content) -> &str {
    match content {
        Content::Choice(choice) => &choice.options[choice.right],
        Content::Cloze(cloze) => &cloze.accepted[0],
        Content::Typed(typed) => &typed.accepted[0],
    }
}

fn sentence(cloze: &ClozeContent) -> String {
    format!("{}{GAP}{}", cloze.before, cloze.after)
}
