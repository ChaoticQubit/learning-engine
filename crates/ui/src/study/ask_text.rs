use contract::Ask;

/// The words that ask a question, with the gap of a blanked word shown.
pub fn ask_text(ask: &Ask) -> String {
    match ask {
        Ask::Choice { prompt, .. } | Ask::Typed { prompt } => prompt.clone(),
        Ask::Cloze { before, after } => format!("{before}____{after}"),
    }
}
