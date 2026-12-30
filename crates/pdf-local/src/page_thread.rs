use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Builder;

use contract::PageIndex;
use gateway_pdf::{PageMarks, PageWords, PdfError};
use hayro::hayro_interpret::InterpreterCache;
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::page::Page;

use crate::page_marks::page_marks;
use crate::page_words::page_words;
use crate::shielded::shielded;

type Read<T> = for<'a> fn(&'a Page<'a>, &InterpreterCache<'a>) -> Result<T, PdfError>;

/// One read of one page. It returns whether the cache can no longer be trusted.
type Job = Box<dyn for<'a> FnOnce(Option<&'a Page<'a>>, &InterpreterCache<'a>) -> bool + Send>;

/// The thread that reads the pages of one document. The library's font cache
/// cannot move between threads, so it lives here for as long as the document.
pub(crate) struct PageThread {
    requests: Sender<(PageIndex, Job)>,
}

impl PageThread {
    pub(crate) fn start(pdf: Arc<Pdf>) -> Result<Self, PdfError> {
        let (requests, received) = channel();
        let thread = Builder::new().name("pdf-pages".to_owned());
        thread
            .spawn(move || serve(&pdf, received))
            .map_err(|_| PdfError::Lost)?;
        Ok(Self { requests })
    }

    /// The words of a page that the caller knows to be there.
    pub(crate) fn words(&self, page: PageIndex) -> Result<PageWords, PdfError> {
        self.ask(page, page_words, |answer| {
            matches!(answer, Err(PdfError::Failed))
        })
    }

    /// The marks of a page that the caller knows to be there.
    pub(crate) fn marks(&self, page: PageIndex) -> Result<PageMarks, PdfError> {
        self.ask(page, page_marks, |answer| {
            matches!(answer, Err(PdfError::Failed) | Ok(PageMarks::TooMuch))
        })
    }

    fn ask<T: Send + 'static>(
        &self,
        page: PageIndex,
        read: Read<T>,
        spoils: fn(&Result<T, PdfError>) -> bool,
    ) -> Result<T, PdfError> {
        let (reply, answer) = channel();
        let job: Job = Box::new(move |page, cache| {
            let answer = shielded(|| read(page.ok_or(PdfError::Failed)?, cache));
            let spoiled = spoils(&answer);
            drop(reply.send(answer));
            spoiled
        });
        self.requests
            .send((page, job))
            .map_err(|_| PdfError::Lost)?;
        answer.recv().unwrap_or(Err(PdfError::Lost))
    }
}

/// Answers until the document is dropped.
fn serve(pdf: &Pdf, requests: Receiver<(PageIndex, Job)>) {
    let mut cache = InterpreterCache::new();
    for (index, job) in requests {
        let at = usize::try_from(index.get()).ok();
        let page = at.and_then(|at| pdf.pages().get(at));
        if job(page, &cache) {
            cache = InterpreterCache::new();
        }
    }
}
