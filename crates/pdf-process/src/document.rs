use std::io;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use contract::{LongestSide, PageIndex, PageSize, Picture};
use gateway_pdf::{
    LONGEST_LABEL, Outline, PageMarks, PageWords, Part, PartPicture, PdfDocument, PdfError,
    TALLEST_PART, ValueError,
};
use serde::de::DeserializeOwned;

use crate::limits::no_later_than;
use crate::marks::{Header, unpack};
use crate::process::{Pipes, Process};
use crate::wire::{Answer, Contents, Question, Size, Text};

/// A document that is open in its process, until a call ends it.
pub(crate) struct ProcessDocument {
    process: Mutex<Option<Process>>,
    pages: u32,
    call: Duration,
    /// No call waits past this.
    end: Option<Instant>,
}

impl ProcessDocument {
    pub(crate) fn new(process: Process, pages: u32, call: Duration, end: Option<Instant>) -> Self {
        Self {
            process: Mutex::new(Some(process)),
            pages,
            call,
            end,
        }
    }

    /// The process is kept only after an answer that arrived whole and in time.
    fn ask<T>(
        &self,
        talk: impl FnOnce(&mut Pipes) -> io::Result<Answer<T>>,
    ) -> Result<T, PdfError> {
        let mut held = self.process.lock().unwrap_or_else(PoisonError::into_inner);
        let mut process = held.take().ok_or(PdfError::Lost)?;
        let answer = process.within(no_later_than(self.call, self.end), talk);
        let answer = answer.map_err(|_| PdfError::Lost)?;
        *held = Some(process);
        Ok(answer?)
    }

    /// Asks for one message and makes the value it stands for.
    fn whole<S, T>(&self, question: &Question) -> Result<T, PdfError>
    where
        S: DeserializeOwned,
        T: TryFrom<S, Error = ValueError>,
    {
        self.ask(|pipes| {
            pipes.ask(question)?;
            match pipes.value::<Answer<S>>()? {
                Ok(sent) => T::try_from(sent).map(Ok).map_err(nonsense),
                Err(refusal) => Ok(Err(refusal)),
            }
        })
    }
}

impl PdfDocument for ProcessDocument {
    fn page_count(&self) -> u32 {
        self.pages
    }

    fn label(&self, page: PageIndex) -> Result<Option<String>, PdfError> {
        self.ask(|pipes| {
            pipes.ask(&Question::Label(page))?;
            match pipes.value::<Answer<Option<String>>>()? {
                Ok(Some(label)) if !may_be_shown(&label) => Err(io::ErrorKind::InvalidData.into()),
                answer => Ok(answer),
            }
        })
    }

    fn sizes(&self) -> Result<Vec<PageSize>, PdfError> {
        self.ask(|pipes| {
            pipes.ask(&Question::Sizes)?;
            pipes.value::<Answer<Vec<PageSize>>>()
        })
    }

    fn outline(&self) -> Result<Outline, PdfError> {
        self.whole::<Contents, _>(&Question::Outline)
    }

    fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        self.whole::<Text, _>(&Question::Words(page))
    }

    fn marks(&self, page: PageIndex) -> Result<PageMarks, PdfError> {
        self.ask(|pipes| {
            pipes.ask(&Question::Marks(page))?;
            match pipes.value::<Answer<Header>>()? {
                Ok(Header::Read {
                    width,
                    height,
                    letters,
                    marks,
                }) => {
                    let size = PageSize { width, height };
                    let page = unpack(size, letters, marks, &pipes.bytes()?);
                    let page = page.ok_or(io::ErrorKind::InvalidData)?;
                    Ok(Ok(PageMarks::Read(page)))
                }
                Ok(Header::TooMuch) => Ok(Ok(PageMarks::TooMuch)),
                Ok(Header::NotOffered) => Ok(Ok(PageMarks::NotOffered)),
                Err(refusal) => Ok(Err(refusal)),
            }
        })
    }

    fn picture(&self, page: PageIndex, longest_side: LongestSide) -> Result<Picture, PdfError> {
        self.ask(|pipes| {
            pipes.ask(&Question::Picture(page, longest_side.get()))?;
            match pipes.value::<Answer<Size>>()? {
                Ok(size) => drawn(pipes, &size).map(Ok),
                Err(refusal) => Ok(Err(refusal)),
            }
        })
    }

    /// A picture of another width than asked for, or taller than any part, is
    /// refused before its pixels are read.
    fn picture_of(&self, page: PageIndex, part: &Part) -> Result<PartPicture, PdfError> {
        self.ask(|pipes| {
            pipes.ask(&Question::Part(page, part.into()))?;
            match pipes.value::<Answer<Option<Size>>>()? {
                Ok(Some(size)) if size.width == part.width() && size.height <= TALLEST_PART => {
                    drawn(pipes, &size).map(|picture| Ok(PartPicture::Drawn(picture)))
                }
                Ok(Some(_)) => Err(io::ErrorKind::InvalidData.into()),
                Ok(None) => Ok(Ok(PartPicture::NotOffered)),
                Err(refusal) => Ok(Err(refusal)),
            }
        })
    }
}

/// The picture whose pixels are the next message.
fn drawn(pipes: &mut Pipes, size: &Size) -> io::Result<Picture> {
    let pixels = pipes.bytes()?;
    Picture::new(size.width, size.height, pixels).map_err(nonsense)
}

/// What [`PdfDocument::label`] promises, which the other side may not keep.
fn may_be_shown(label: &str) -> bool {
    label.chars().count() <= LONGEST_LABEL && !label.contains(char::is_control)
}

fn nonsense(why: impl std::error::Error + Send + Sync + 'static) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}
