use uuid::Uuid;

/// The drawing on the front of a book that has no picture of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Waves,
    Lake,
    Sun,
}

impl Cover {
    /// The same book has the same cover every time.
    pub fn of(book: Uuid) -> Self {
        match book.as_u128() % 3 {
            0 => Self::Waves,
            1 => Self::Lake,
            _ => Self::Sun,
        }
    }
}
