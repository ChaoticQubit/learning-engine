use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Builder;

use contract::PageIndex;
use gateway_pdf::{PageWords, PdfError};
use hayro::hayro_interpret::InterpreterCache;
use hayro::hayro_syntax::Pdf;

use crate::page_words::page_words;
use crate::shielded::shielded;

type Answer = Result<PageWords, PdfError>;

/// The thread that reads the words of one document. The library's font cache
/// cannot move between threads, so it lives here for as long as the document.
pub(crate) struct WordThread {
    requests: Sender<(PageIndex, Sender<Answer>)>,
}

impl WordThread {
    pub(crate) fn start(pdf: Arc<Pdf>) -> Result<Self, PdfError> {
        let (requests, received) = channel();
        let thread = Builder::new().name("pdf-words".to_owned());
        thread
            .spawn(move || serve(&pdf, received))
            .map_err(|_| PdfError::Failed)?;
        Ok(Self { requests })
    }

    /// The words of a page that the caller knows to be there.
    pub(crate) fn words(&self, page: PageIndex) -> Answer {
        let (reply, answer) = channel();
        self.requests
            .send((page, reply))
            .map_err(|_| PdfError::Failed)?;
        answer.recv().unwrap_or(Err(PdfError::Failed))
    }
}

/// Answers until the document is dropped.
fn serve(pdf: &Pdf, requests: Receiver<(PageIndex, Sender<Answer>)>) {
    let mut cache = InterpreterCache::new();
    for (index, reply) in requests {
        let answer = shielded(|| {
            let at = usize::try_from(index.get()).ok();
            let page = at.and_then(|at| pdf.pages().get(at));
            page_words(page.ok_or(PdfError::Failed)?, &cache)
        });
        if answer == Err(PdfError::Failed) {
            cache = InterpreterCache::new();
        }
        drop(reply.send(answer));
    }
}
