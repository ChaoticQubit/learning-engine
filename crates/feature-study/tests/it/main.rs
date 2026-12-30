mod answers;
mod cards;
mod guess;
mod overrule;
mod reading;
mod refusals;
mod rounds;
mod score;

use std::sync::Arc;

use contract::{
    BookId, CharRange, Help, Judgement, Memory, PageIndex, QuestionId, Quote, Reply, Scope,
    StudyCards, Timestamp, Verdict,
};
use feature_study::{Study, StudyError};
use gateway_store::{Answer, Grader, Question, QuestionState, StudyStore};
use testkit::samples::{id, question, scope};
use testkit::{MemoryStore, run};

const RIGHT: &str = "mitochondria";
const WRONG: &str = "ribosome";
const UNCLEAR: &str = "chloroplast";
const TYPED: &str =
    r#"{"prompt":"Which organelle makes ATP?","accepted":["mitochondria"],"wrong":["ribosome"]}"#;

fn at(minutes: i64) -> Timestamp {
    Timestamp::from_millis(minutes * 60_000)
}

fn key(number: u128) -> QuestionId {
    id(number)
}

fn source() -> (BookId, Quote) {
    let quote = Quote {
        text: "Mitochondria make ATP.".into(),
        page: PageIndex::new(4),
        range: CharRange::new(0, 22).expect("a range"),
        boxes: Vec::new(),
    };
    (id(70), quote)
}

/// A question that can be asked, unlike the sample it is made from.
fn typed(number: u128) -> Question {
    let (book, quote) = source();
    Question {
        book: Some(book),
        format: "typed".into(),
        content: TYPED.into(),
        quotes: vec![quote],
        ..question(number)
    }
}

fn reply(number: u128, question: u128, text: &str) -> Reply {
    Reply {
        id: id(number),
        question: id(question),
        text: text.into(),
        help: Help::None,
        taken_ms: 1500,
    }
}

fn judgement(number: u128, question: u128, knew: bool) -> Judgement {
    Judgement {
        id: id(number),
        question: id(question),
        answer: id(0),
        knew,
        taken_ms: 700,
    }
}

const CHOICE: &str = r#"{"prompt":"p","options":["a","b"],"right":0}"#;

fn in_format(format: &str, content: &str) -> Question {
    Question {
        format: format.into(),
        content: content.into(),
        ..typed(1)
    }
}

/// One learner at a study screen over a store in memory.
struct Desk {
    store: Arc<MemoryStore>,
    study: Study,
    scope: Scope,
}

impl Desk {
    fn with(questions: &[Question]) -> Self {
        let store = Arc::new(MemoryStore::default());
        let scope = scope(1);
        run(store.add_questions(&scope, questions, &[])).expect("saved");
        let study = Study::new(store.clone());
        Self {
            store,
            study,
            scope,
        }
    }

    fn answer(&self, minute: i64, reply: &Reply) -> Result<Verdict, StudyError> {
        run(self.study.answer(&self.scope, at(minute), reply))
    }

    /// Judges the reply last given, as the screen does.
    fn judge(&self, minute: i64, said: &Judgement) -> Result<Verdict, StudyError> {
        let log = run(self.store.answers(&self.scope, said.question));
        let log = log.unwrap_or_default();
        let last = log.iter().rfind(|one| one.grader == Grader::Exact);
        let answer = last.map_or(said.answer, |one| one.id);
        self.judge_of(minute, &Judgement { answer, ..*said })
    }

    fn judge_of(&self, minute: i64, said: &Judgement) -> Result<Verdict, StudyError> {
        run(self.study.judge(&self.scope, at(minute), said))
    }

    fn cards(&self, minute: i64, limit: u32) -> Result<StudyCards, StudyError> {
        run(self.study.cards(&self.scope, at(minute), limit))
    }

    fn asked(&self, minute: i64) -> Vec<QuestionId> {
        let found = self.cards(minute, 200).expect("cards");
        found.cards.iter().map(|card| card.question).collect()
    }

    fn stored(&self, number: u128) -> Vec<Answer> {
        run(self.store.answers(&self.scope, id(number))).expect("a question")
    }

    fn state(&self, number: u128) -> QuestionState {
        let found = run(self.store.question(&self.scope, id(number)));
        found.ok().flatten().expect("a question").state
    }

    fn memory(&self, number: u128) -> Option<Memory> {
        run(self.store.memory(&self.scope, id(number))).expect("a question")
    }

    fn set_state(&self, number: u128, state: QuestionState) {
        run(self.store.set_state(&self.scope, id(number), state)).expect("a question");
    }
}
