use contract::{BookId, NewQuestion, PageIndex, PageView, QuestionId, Quote};
use feature_drafts::{Draft, Hand};
use feature_library::quote;
use tokio::sync::mpsc::Sender;
use uuid::Uuid;

/// Makes each draft a question to save. One whose proof cannot be quoted is
/// left.
pub(crate) struct Quoting {
    pub(crate) book: BookId,
    pub(crate) page: PageIndex,
    pub(crate) view: PageView,
}

/// Sends each draft on as it comes.
pub(crate) struct Sending {
    pub(crate) quoting: Quoting,
    pub(crate) to: Sender<NewQuestion>,
}

impl Hand for Sending {
    fn hand(&mut self, draft: Draft) {
        let Quoting { book, page, view } = &self.quoting;
        let Some(quote) = quoted(*page, view, &draft) else {
            return;
        };
        let sent = self.to.try_send(NewQuestion {
            id: QuestionId::from_uuid(Uuid::new_v4()),
            book: *book,
            quotes: vec![quote],
            content: draft.content,
        });
        assert!(sent.is_ok(), "no more drafts than were wished for");
    }
}

/// The sentences of the proof, or its own words when they are too long to save.
fn quoted(page: PageIndex, view: &PageView, draft: &Draft) -> Option<Quote> {
    let sentences = quote(page, view, draft.sentences);
    sentences.or_else(|_| quote(page, view, draft.words)).ok()
}
