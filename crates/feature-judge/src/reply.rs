use contract::{Reading, Ruling};
use serde::Deserialize;

const LONGEST_REASON: usize = 300;

/// The reply as the model is asked to write it.
#[derive(Deserialize)]
struct Said {
    reason: String,
    verdict: Ruling,
}

/// `None` when the reply is not a verdict with a sentence that says something.
pub(crate) fn reading(json: &str) -> Option<Reading> {
    let Said { reason, verdict } = serde_json::from_str(json).ok()?;
    let reason = plain(&reason);
    (!reason.is_empty()).then_some(Reading {
        ruling: verdict,
        reason,
    })
}

/// One line without control or unseen characters and without the marks of bold
/// and code, cut at a word to the longest a reason may be.
fn plain(text: &str) -> String {
    let unmarked = text.replace("**", "").replace('`', "");
    let seen: String = unmarked
        .chars()
        .filter(|&character| !is_unseen(character))
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    let mut line = String::new();
    let mut length = 0;
    for word in seen.split_whitespace() {
        let added = word.chars().count() + usize::from(length > 0);
        if length + added > LONGEST_REASON {
            break;
        }
        if length > 0 {
            line.push(' ');
        }
        line.push_str(word);
        length += added;
    }
    line
}

/// Characters that show nothing but can turn around or hide what is shown.
fn is_unseen(character: char) -> bool {
    matches!(character, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{61c}' | '\u{ad}')
}
