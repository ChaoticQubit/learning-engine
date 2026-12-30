//! What the two sides say to each other, besides the file and the pixels.

use contract::{CharRange, PageIndex, Rect};
use gateway_pdf::{
    Cover, Frame, Outline, OutlineEntry, PageWords, Part, PdfError, Spot, ValueError, Word,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) enum Question {
    Label(PageIndex),
    Outline,
    Sizes,
    Words(PageIndex),
    Marks(PageIndex),
    Picture(PageIndex, u32),
    Part(PageIndex, Asked),
}

pub(crate) type Answer<T> = Result<T, Refusal>;

/// [`PdfError`] as it is sent.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) enum Refusal {
    Damaged,
    Locked,
    NoSuchPage { page: PageIndex, count: u32 },
    PageTooLarge,
    NoSuchPart,
    TooLarge,
    Failed,
    Lost,
}

/// Turns the errors of the list into what is sent and back. One that is not in
/// the list is sent as `Failed`.
macro_rules! sent_as_it_is {
    ($($kind:ident $({ $($field:ident),+ })?),+) => {
        impl From<PdfError> for Refusal {
            fn from(error: PdfError) -> Self {
                match error {
                    $(PdfError::$kind $({ $($field),+ })? => Self::$kind $({ $($field),+ })?,)+
                    _ => Self::Failed,
                }
            }
        }

        impl From<Refusal> for PdfError {
            fn from(refusal: Refusal) -> Self {
                match refusal {
                    $(Refusal::$kind $({ $($field),+ })? => Self::$kind $({ $($field),+ })?,)+
                }
            }
        }
    };
}

sent_as_it_is!(
    Damaged,
    Locked,
    NoSuchPage { page, count },
    PageTooLarge,
    NoSuchPart,
    TooLarge,
    Failed,
    Lost
);

/// [`PageWords`] as it is sent.
#[derive(Serialize, Deserialize)]
pub(crate) struct Text {
    text: String,
    words: Vec<(CharRange, Rect)>,
}

impl From<&PageWords> for Text {
    fn from(page: &PageWords) -> Self {
        let words = page.words().iter().map(|word| (word.range, word.place));
        Self {
            text: page.text().to_owned(),
            words: words.collect(),
        }
    }
}

impl TryFrom<Text> for PageWords {
    type Error = ValueError;

    fn try_from(sent: Text) -> Result<Self, ValueError> {
        let words = sent.words.into_iter();
        let words = words.map(|(range, place)| Word { range, place });
        Self::new(sent.text, words.collect())
    }
}

/// [`Outline`] as it is sent.
#[derive(Serialize, Deserialize)]
pub(crate) struct Contents(Vec<Line>);

#[derive(Serialize, Deserialize)]
struct Line {
    title: String,
    level: u8,
    page: PageIndex,
    spot: Option<(Option<f64>, Option<f64>)>,
}

impl From<&Outline> for Contents {
    fn from(outline: &Outline) -> Self {
        let line = |entry: &OutlineEntry| Line {
            title: entry.title().to_owned(),
            level: entry.level(),
            page: entry.page(),
            spot: entry.spot().map(|spot| (spot.across(), spot.down())),
        };
        Self(outline.entries().iter().map(line).collect())
    }
}

impl TryFrom<Contents> for Outline {
    type Error = ValueError;

    fn try_from(sent: Contents) -> Result<Self, ValueError> {
        let entry = |line: Line| {
            let spot = line.spot.map(|(across, down)| Spot::new(across, down));
            OutlineEntry::new(line.title, line.level, line.page, spot.transpose()?)
        };
        let entries = sent.0.into_iter().map(entry);
        Self::new(entries.collect::<Result<_, _>>()?)
    }
}

/// [`Part`] as it is asked for: the sides of its frame, its width and the
/// sides of each cover with whether it is the one asked about.
#[derive(Serialize, Deserialize)]
pub(crate) struct Asked {
    frame: [f32; 4],
    width: u32,
    covers: Vec<([f32; 4], bool)>,
}

impl From<&Part> for Asked {
    fn from(part: &Part) -> Self {
        let covers = part.covers().iter();
        Self {
            frame: sides(part.frame()),
            width: part.width(),
            covers: covers
                .map(|cover| (sides(cover.frame), cover.asked))
                .collect(),
        }
    }
}

impl Asked {
    /// `None` for a part that may not be asked for.
    pub(crate) fn part(self) -> Option<Part> {
        let covers = self
            .covers
            .into_iter()
            .map(|(sides, asked)| framed(sides).map(|frame| Cover { frame, asked }));
        let covers = covers.collect::<Option<_>>()?;
        Part::new(framed(self.frame)?, self.width, covers)
    }
}

pub(crate) fn sides(frame: Frame) -> [f32; 4] {
    let (left, top) = (frame.left(), frame.top());
    [left, top, frame.right(), frame.bottom()]
}

fn framed([left, top, right, bottom]: [f32; 4]) -> Option<Frame> {
    Frame::new(left, top, right, bottom)
}

/// The sides of a picture. Its pixels follow as a message of their own.
#[derive(Serialize, Deserialize)]
pub(crate) struct Size {
    pub(crate) width: u32,
    pub(crate) height: u32,
}
