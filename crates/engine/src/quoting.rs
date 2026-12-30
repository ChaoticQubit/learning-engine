use contract::{BookId, NewQuestion, PageIndex, PageView, QuestionId, Quote};
use feature_drafts::{Draft, Hand, Thrown};
use feature_library::quote;
use tokio::sync::mpsc::Sender;
use uuid::Uuid;

/// The page whose words the quotes of the questions are.
pub(crate) struct Quoting {
    pub(crate) book: BookId,
    pub(crate) page: PageIndex,
    pub(crate) view: PageView,
}

impl Quoting {
    /// The draft as a new question. `None` when no quote of it can be saved.
    fn question(&self, draft: Draft) -> Option<NewQuestion> {
        let quote = quoted(self.page, &self.view, &draft)?;
        Some(NewQuestion {
            id: QuestionId::from_uuid(Uuid::new_v4()),
            book: self.book,
            quotes: vec![quote],
            content: draft.content,
        })
    }
}

/// Sends each draft on as it comes.
pub(crate) struct Sending {
    pub(crate) quoting: Quoting,
    pub(crate) to: Sender<NewQuestion>,
}

impl Hand for Sending {
    fn hand(&mut self, draft: Draft) {
        let Some(question) = self.quoting.question(draft) else {
            return;
        };
        let sent = self.to.try_send(question);
        assert!(sent.is_ok(), "no more drafts than were wished for");
    }
}

/// Keeps the questions of a writing and the furthest check that threw one out.
pub(crate) struct Taking {
    pub(crate) quoting: Quoting,
    pub(crate) made: Vec<NewQuestion>,
    pub(crate) furthest: Option<Thrown>,
    /// The positions of the held questions that thrown ones repeat.
    pub(crate) repeated: Vec<usize>,
}

impl Hand for Taking {
    fn hand(&mut self, draft: Draft) {
        match self.quoting.question(draft) {
            Some(question) => self.made.push(question),
            None => self.thrown(Thrown::NotQuotable),
        }
    }

    fn repeated(&mut self, held: &[usize]) {
        self.repeated.extend_from_slice(held);
    }

    fn thrown(&mut self, why: Thrown) {
        self.furthest = self.furthest.max(Some(why));
    }
}

/// The sentences of the proof, or its own words when they are too long to save.
fn quoted(page: PageIndex, view: &PageView, draft: &Draft) -> Option<Quote> {
    let sentences = quote(page, view, draft.sentences);
    sentences.or_else(|_| quote(page, view, draft.words)).ok()
}
