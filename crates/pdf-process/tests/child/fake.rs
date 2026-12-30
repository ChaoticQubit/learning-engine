use std::io::{self, Write};
use std::net::TcpStream;
use std::process::exit;
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

use contract::{CharRange, LongestSide, PageIndex, PageSize, Picture, Rect};
use gateway_pdf::{
    Outline, OutlineEntry, PageMarks, PageWords, Part, PartPicture, PdfDocument, PdfError,
    PdfReader, Spot, Word,
};

use crate::marked::{heavy, two_of_each};

/// Set when the program shall stay after its input has ended.
pub(crate) static STAY: OnceLock<()> = OnceLock::new();

/// A reader whose document holds the bytes it was made from.
pub(crate) struct Fake;

struct Document {
    text: String,
    /// Open for as long as the process lives, so a test sees it end.
    _alive: Option<TcpStream>,
}

impl PdfReader for Fake {
    fn open(&self, pdf: Arc<[u8]>) -> Result<Box<dyn PdfDocument>, PdfError> {
        let text = String::from_utf8_lossy(&pdf).into_owned();
        match text.as_str() {
            "locked" => return Err(PdfError::Locked),
            "damaged" => return Err(PdfError::Damaged),
            "hang" => hang(),
            _ => {}
        }
        let alive = text.starts_with("127.").then(|| TcpStream::connect(&text));
        let alive = alive.transpose().map_err(|_| PdfError::Failed)?;
        Ok(Box::new(Document {
            text,
            _alive: alive,
        }))
    }
}

impl PdfDocument for Document {
    fn page_count(&self) -> u32 {
        100
    }

    fn label(&self, page: PageIndex) -> Result<Option<String>, PdfError> {
        match page.get() {
            0 => Ok(Some(self.text.clone())),
            1 => Ok(None),
            _ => Err(PdfError::Damaged),
        }
    }

    /// The file picks: a refusal, more than an answer holds, or bytes past the
    /// protocol. Any other gives two entries titled with it.
    fn sizes(&self) -> Result<Vec<PageSize>, PdfError> {
        let width = self.text.len() as f32;
        let shape = PageSize {
            width,
            height: 100.0,
        };
        Ok(vec![shape; self.page_count() as usize])
    }

    fn outline(&self) -> Result<Outline, PdfError> {
        if let Some(json) = self.text.strip_prefix("sends:") {
            let length = u32::try_from(json.len()).map_err(|_| PdfError::Failed)?;
            cut_answer(&[&length.to_le_bytes(), json.as_bytes()].concat())
        }
        match self.text.as_str() {
            "refused" => Err(PdfError::Damaged),
            "much" => entries(&self.text, 200),
            _ => entries(&self.text, 2),
        }
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        match page.get() {
            0 => one_word(&self.text),
            1 => hang(),
            2 => exit(3),
            3 => cut_answer(&[100, 0, 0, 0, b'{']),
            4 => cut_answer(&u32::MAX.to_le_bytes()),
            5 => cut_answer(&[2, 0, 0, 0, b'n', b'o']),
            6 => much_on_error_output(&self.text),
            7 => {
                let _ = STAY.set(());
                one_word(&self.text)
            }
            8 => Err(PdfError::PageTooLarge),
            9 => Err(PdfError::Damaged),
            10 => Err(PdfError::Locked),
            11 => Err(PdfError::Failed),
            13 => Err(PdfError::Lost),
            14 => Err(PdfError::TooLarge),
            #[cfg(unix)]
            12 => one_word(&own_group()?),
            _ => Err(PdfError::NoSuchPage {
                page,
                count: self.page_count(),
            }),
        }
    }

    /// Page 0 holds a little, page 1 the most. The last page sends what the
    /// file says.
    fn marks(&self, page: PageIndex) -> Result<PageMarks, PdfError> {
        match page.get() {
            0 => two_of_each().map(PageMarks::Read),
            1 => heavy().map(PageMarks::Read),
            2 => Ok(PageMarks::TooMuch),
            3 => Ok(PageMarks::NotOffered),
            99 => send_marks(&self.text),
            _ => Err(PdfError::Damaged),
        }
    }

    /// On page 0 a row as wide as asked whose pixels tell the part, on page 1
    /// one of another width, on page 2 none.
    fn picture_of(&self, page: PageIndex, part: &Part) -> Result<PartPicture, PdfError> {
        match page.get() {
            0 => row(part.width(), told(part)).map(PartPicture::Drawn),
            1 => row(part.width() + 1, told(part)).map(PartPicture::Drawn),
            2 => Ok(PartPicture::NotOffered),
            _ => Err(PdfError::NoSuchPart),
        }
    }

    /// One row of `side` pixels.
    fn picture(&self, _: PageIndex, side: LongestSide) -> Result<Picture, PdfError> {
        let bytes = (0..side.get() * 4).map(|at| at as u8).collect();
        Picture::new(side.get(), 1, bytes).map_err(|_| PdfError::Failed)
    }
}

/// A number that differs when the frame or a cover does.
fn told(part: &Part) -> u8 {
    let covers = part.covers().iter();
    let covers = covers.map(|cover| cover.frame.right() + f32::from(u8::from(cover.asked)));
    (part.frame().bottom() + covers.sum::<f32>()) as u32 as u8
}

fn row(width: u32, byte: u8) -> Result<Picture, PdfError> {
    let bytes = vec![byte; width as usize * 4];
    Picture::new(width, 1, bytes).map_err(|_| PdfError::Failed)
}

fn one_word(text: &str) -> Result<PageWords, PdfError> {
    let end = u32::try_from(text.chars().count()).map_err(|_| PdfError::Failed)?;
    let range = CharRange::new(0, end).map_err(|_| PdfError::Failed)?;
    let place = Rect::new(0.1, 0.2, 0.3, 0.4).map_err(|_| PdfError::Failed)?;
    let words = vec![Word { range, place }];
    PageWords::new(text.to_owned(), words).map_err(|_| PdfError::Failed)
}

/// Entries from page 7 on, each a level below the first, which has a spot.
fn entries(title: &str, count: u32) -> Result<Outline, PdfError> {
    let spot = Spot::new(None, Some(0.25)).map_err(|_| PdfError::Failed)?;
    let entry = |at: u32| {
        let page = PageIndex::new(7 + at);
        let spot = (at == 0).then_some(spot);
        OutlineEntry::new(title.to_owned(), u8::from(at > 0), page, spot)
    };
    let entries = (0..count).map(entry).collect::<Result<_, _>>();
    let outline = entries.and_then(Outline::new);
    outline.map_err(|_| PdfError::Failed)
}

fn hang() -> ! {
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

/// Writes `bytes` past the protocol and ends.
fn cut_answer(bytes: &[u8]) -> ! {
    let mut output = io::stdout();
    let written = output.write_all(bytes).and_then(|()| output.flush());
    exit(i32::from(written.is_err()))
}

/// Writes the header and the body of `sends:<header>|<body in hex>`, each as a
/// message, and ends.
fn send_marks(text: &str) -> ! {
    let sent = text.strip_prefix("sends:").unwrap_or_default();
    let (header, body) = sent.split_once('|').unwrap_or_default();
    let digits = body.as_bytes().chunks(2);
    let body = digits.filter_map(|two| u8::from_str_radix(str::from_utf8(two).ok()?, 16).ok());
    let mut bytes = Vec::new();
    for message in [header.as_bytes(), &body.collect::<Vec<u8>>()] {
        let length = u32::try_from(message.len()).unwrap_or_default();
        bytes.extend(length.to_le_bytes());
        bytes.extend(message);
    }
    cut_answer(&bytes)
}

fn much_on_error_output(text: &str) -> Result<PageWords, PdfError> {
    let block = [b'e'; 64 * 1024];
    let mut error = io::stderr().lock();
    for _ in 0..160 {
        error.write_all(&block).map_err(|_| PdfError::Failed)?;
    }
    one_word(text)
}

/// `leads` when the process is the first of its own group.
#[cfg(unix)]
fn own_group() -> Result<String, PdfError> {
    let id = std::process::id().to_string();
    let mut ps = std::process::Command::new("ps");
    let said = ps.args(["-o", "pgid=", "-p", &id]).output();
    let said = said.map_err(|_| PdfError::Failed)?.stdout;
    let group = String::from_utf8_lossy(&said).trim().to_owned();
    Ok(if group == id {
        "leads".to_owned()
    } else {
        group
    })
}
