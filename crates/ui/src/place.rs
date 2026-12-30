use contract::{BookId, QuestionId};
use uuid::Uuid;

/// Where the learner is. It is kept after the `#` of the address, so that a
/// reload and the back button work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Today,
    Books,
    /// Studying what is due.
    Study,
    /// The screen of one book with its chapters.
    Book {
        book: BookId,
    },
    /// Ticking what to practise.
    Pick,
    /// Studying what was chosen.
    Chosen,
    /// A book at the place where it was left.
    Read {
        book: BookId,
    },
    /// A page of a book, counted from 0; the address counts from 1.
    Page {
        book: BookId,
        page: u32,
    },
    Questions {
        book: BookId,
    },
    /// The pencil marks of a book, at whatever step they are.
    Marks {
        book: BookId,
    },
    /// A page with the passage of a question marked on it. The words stay out
    /// of the address.
    Passage {
        book: BookId,
        page: u32,
        question: QuestionId,
    },
}

impl Place {
    pub fn parse(address: &str) -> Self {
        let path = address.strip_prefix("#/").unwrap_or_default();
        let parts: Vec<&str> = path.split('/').collect();
        match parts.as_slice() {
            ["books"] => Self::Books,
            ["study"] => Self::Study,
            ["study", "chosen"] => Self::Chosen,
            ["pick"] => Self::Pick,
            ["book", book] => book_of(book).map_or_else(Self::default, |book| Self::Book { book }),
            ["book", book, "read"] => {
                book_of(book).map_or_else(Self::default, |book| Self::Read { book })
            }
            ["book", book, "page", page] => page_of(book, page).unwrap_or_default(),
            ["book", book, "page", page, "question", question] => {
                passage_of(book, page, question).unwrap_or_default()
            }
            ["book", book, "marks"] => {
                book_of(book).map_or_else(Self::default, |book| Self::Marks { book })
            }
            ["book", book, "questions"] => {
                book_of(book).map_or_else(Self::default, |book| Self::Questions { book })
            }
            _ => Self::Today,
        }
    }

    pub fn address(self) -> String {
        match self {
            Self::Today => "#/".to_owned(),
            Self::Books => "#/books".to_owned(),
            Self::Study => "#/study".to_owned(),
            Self::Chosen => "#/study/chosen".to_owned(),
            Self::Pick => "#/pick".to_owned(),
            Self::Book { book } => format!("#/book/{}", book.uuid()),
            Self::Read { book } => format!("#/book/{}/read", book.uuid()),
            Self::Questions { book } => format!("#/book/{}/questions", book.uuid()),
            Self::Marks { book } => format!("#/book/{}/marks", book.uuid()),
            Self::Page { book, page } => {
                format!("#/book/{}/page/{}", book.uuid(), page.saturating_add(1))
            }
            Self::Passage {
                book,
                page,
                question,
            } => format!(
                "{}/question/{}",
                Self::Page { book, page }.address(),
                question.uuid()
            ),
        }
    }
}

fn book_of(text: &str) -> Option<BookId> {
    Uuid::parse_str(text).ok().map(BookId::from_uuid)
}

fn page_of(book: &str, page: &str) -> Option<Place> {
    let page = page.parse::<u32>().ok()?.checked_sub(1)?;
    let book = book_of(book)?;
    Some(Place::Page { book, page })
}

fn passage_of(book: &str, page: &str, question: &str) -> Option<Place> {
    let question = QuestionId::from_uuid(Uuid::parse_str(question).ok()?);
    match page_of(book, page)? {
        Place::Page { book, page } => Some(Place::Passage {
            book,
            page,
            question,
        }),
        _ => None,
    }
}
