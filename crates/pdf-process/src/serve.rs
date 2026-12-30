use std::io::{self, Read, Write};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread::Builder;
use std::time::Duration;

use contract::{LongestSide, PageIndex, PageSize, Picture};
use gateway_pdf::{PageMarks, PartPicture, PdfDocument, PdfError, PdfReader};

use crate::frame;
use crate::marks::{Header, header, pack};
use crate::wire::{Answer, Asked, Contents, Question, Refusal, Size, Text};

const LARGEST_FILE: usize = 512 << 20;
/// Holds the question for a part with every cover it may have.
const LONGEST_QUESTION: usize = 64 << 10;
/// How long an answer that is being written may still take after the end.
const LAST_ANSWER: Duration = Duration::from_millis(100);

/// The other side of [`crate::ProcessPdf`]: reads one file from `input` and
/// answers for it until the input ends. It returns then even in the middle of
/// a call, which the end of the program stops.
pub fn serve<R: PdfReader + 'static>(
    reader: R,
    mut input: impl Read,
    output: impl Write + Send + 'static,
) -> io::Result<()> {
    let file = frame::read_shared(&mut input, LARGEST_FILE)?;
    let (ask, questions) = channel();
    let (done, finished) = channel::<()>();
    let worker = Builder::new().spawn(move || {
        let _done = done;
        answer(&reader, file, &questions, output)
    })?;
    while let Ok(question) = frame::read_value::<Question>(&mut input, LONGEST_QUESTION) {
        if ask.send(question).is_err() {
            break;
        }
    }
    drop(ask);
    if finished.recv_timeout(LAST_ANSWER) == Err(RecvTimeoutError::Timeout) {
        return Ok(());
    }
    let died = |_| Err(io::Error::other("the answering thread died"));
    worker.join().unwrap_or_else(died)
}

/// Opens `file`, then answers each question about it.
fn answer(
    reader: &dyn PdfReader,
    file: Arc<[u8]>,
    questions: &Receiver<Question>,
    mut output: impl Write,
) -> io::Result<()> {
    let document = reader.open(file);
    let pages: Answer<u32> = match &document {
        Ok(document) => Ok(document.page_count()),
        Err(error) => Err((*error).into()),
    };
    frame::write_value(&mut output, &pages)?;
    let Ok(document) = document else {
        return Ok(());
    };
    for question in questions {
        match question {
            Question::Label(page) => label(document.as_ref(), page, &mut output)?,
            Question::Outline => outline(document.as_ref(), &mut output)?,
            Question::Sizes => sizes(document.as_ref(), &mut output)?,
            Question::Words(page) => words(document.as_ref(), page, &mut output)?,
            Question::Marks(page) => marks(document.as_ref(), page, &mut output)?,
            Question::Picture(page, side) => picture(document.as_ref(), page, side, &mut output)?,
            Question::Part(page, asked) => part(document.as_ref(), page, asked, &mut output)?,
        }
    }
    Ok(())
}

fn label(document: &dyn PdfDocument, page: PageIndex, to: &mut impl Write) -> io::Result<()> {
    let label = document.label(page).map_err(Refusal::from);
    frame::write_value(to, &label)
}

fn sizes(document: &dyn PdfDocument, to: &mut impl Write) -> io::Result<()> {
    let sizes: Answer<Vec<PageSize>> = document.sizes().map_err(Refusal::from);
    frame::write_value(to, &sizes)
}

fn outline(document: &dyn PdfDocument, to: &mut impl Write) -> io::Result<()> {
    let outline = document.outline();
    let outline: Answer<Contents> = outline
        .map(|outline| (&outline).into())
        .map_err(Refusal::from);
    frame::write_value(to, &outline)
}

fn words(document: &dyn PdfDocument, page: PageIndex, to: &mut impl Write) -> io::Result<()> {
    let words = document.words(page);
    let text: Answer<Text> = words.map(|words| (&words).into()).map_err(Refusal::from);
    frame::write_value(to, &text)
}

fn marks(document: &dyn PdfDocument, page: PageIndex, to: &mut impl Write) -> io::Result<()> {
    let marks = document.marks(page).map_err(Refusal::from);
    let header: Answer<Header> = marks.as_ref().map(header).map_err(|refusal| *refusal);
    frame::write_value(to, &header)?;
    match marks {
        Ok(PageMarks::Read(page)) => frame::write(to, &pack(&page)),
        _ => Ok(()),
    }
}

fn picture(
    document: &dyn PdfDocument,
    page: PageIndex,
    side: u32,
    to: &mut impl Write,
) -> io::Result<()> {
    let side = LongestSide::new(side).map_err(|_| PdfError::Failed);
    let picture = side.and_then(|side| document.picture(page, side));
    match picture {
        Ok(picture) => {
            frame::write_value(to, &Answer::Ok(size(&picture)))?;
            frame::write(to, picture.pixels())
        }
        Err(error) => frame::write_value(to, &Answer::<Size>::Err(error.into())),
    }
}

fn part(
    document: &dyn PdfDocument,
    page: PageIndex,
    asked: Asked,
    to: &mut impl Write,
) -> io::Result<()> {
    let part = asked.part().ok_or(PdfError::Failed);
    let drawn = part.and_then(|part| document.picture_of(page, &part));
    let header: Answer<Option<Size>> = match &drawn {
        Ok(PartPicture::Drawn(picture)) => Ok(Some(size(picture))),
        Ok(PartPicture::NotOffered) => Ok(None),
        Err(error) => Err((*error).into()),
    };
    frame::write_value(to, &header)?;
    match drawn {
        Ok(PartPicture::Drawn(picture)) => frame::write(to, picture.pixels()),
        _ => Ok(()),
    }
}

fn size(picture: &Picture) -> Size {
    Size {
        width: picture.width(),
        height: picture.height(),
    }
}
