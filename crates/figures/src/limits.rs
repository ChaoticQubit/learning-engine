/// The most captions a page may have to have figures.
pub const MOST_CAPTIONS: usize = 50;

/// The most letters of a caption that are kept.
pub const MOST_CAPTION_LETTERS: usize = 1_000;

/// The most figures a book may have. Later ones are left out.
pub const MOST_FIGURES: usize = 5_000;

/// The least width and height of a frame, in points.
pub const LEAST_SIDE: f32 = 18.0;

/// The most pictures without a caption that are listed for a book.
pub const MOST_LOOSE: usize = 5_000;

/// The most sentences kept that name one figure.
pub const MOST_MENTIONS: usize = 20;

/// The most letters of such a sentence.
pub const MOST_SENTENCE_LETTERS: usize = 1_000;

/// The most letters of the text around the sentences of one figure.
pub const MOST_AROUND_LETTERS: usize = 6_600;

/// The most numbers a book may name.
pub const MOST_NAMED: usize = 10_000;

/// The most bytes of text held for one book.
pub const MOST_HELD_LETTERS: usize = 16_000_000;
