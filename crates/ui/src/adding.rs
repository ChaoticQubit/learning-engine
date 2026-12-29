use contract::{AddedBook, BookCard, Code, ErrorBody};

use crate::error::BackendError;
use crate::refusal::refusal;

/// The most bytes the program takes for one book.
const LARGEST_FILE: u64 = 500_000_000;

/// Why a file of `size` bytes is not sent. Said here, because the program stops
/// reading such a file half way, and a browser may then not hear its answer.
pub fn too_large(size: u64) -> Option<String> {
    (size > LARGEST_FILE).then(|| {
        refusal(&BackendError::Answered(ErrorBody {
            code: Code::TooLarge,
            message: String::new(),
        }))
    })
}

/// The title a file name suggests, for the learner to change.
pub fn title_from_file(name: &str) -> String {
    let name = name.trim();
    let ending = name.len().checked_sub(4).filter(|&at| {
        let ending = name.get(at..);
        ending.is_some_and(|ending| ending.eq_ignore_ascii_case(".pdf"))
    });
    let stem = ending.map_or(name, |at| &name[..at]);
    let words = stem.split(|c: char| c == '_' || c.is_whitespace());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

/// What to say once a file was added. `known` are the books listed before.
pub fn added_note(added: &AddedBook, known: &[BookCard]) -> String {
    let title = &added.book.title;
    if known.iter().any(|book| book.id == added.book.id) {
        return format!("“{title}” was already in your books.");
    }
    if added.has_text {
        return format!("“{title}” was added.");
    }
    format!("“{title}” was added, but this book has no text, so there are no words to pick from.")
}
