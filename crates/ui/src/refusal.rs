use contract::Code;

use crate::error::BackendError;

/// Why something did not work, in words for the learner.
pub fn refusal(why: &BackendError) -> String {
    let BackendError::Answered(body) = why else {
        return "The program is not running. Start it, then try again.".to_owned();
    };
    let words = match body.code {
        Code::TooLarge => "This file is too large. A book may have up to 500 MB and 5000 pages.",
        Code::Locked => "This PDF is locked with a password. Remove the password, then add it.",
        Code::BadFile => "This file is damaged, or it is not a PDF.",
        Code::NotReadable => "This could not be read.",
        Code::WrongContentType => "Only a PDF can be added.",
        Code::NotAllowed => {
            "This window cannot use the app. Start the app again, or use the window it opened."
        }
        _ => return sentence(&body.message),
    };
    words.to_owned()
}

/// The program's message as a sentence on a screen.
fn sentence(message: &str) -> String {
    let mut rest = message.trim_end_matches('.').chars();
    let first = rest.next().map(|first| first.to_uppercase().to_string());
    format!("{}{}.", first.unwrap_or_default(), rest.as_str())
}
