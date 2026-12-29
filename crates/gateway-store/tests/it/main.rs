use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use async_trait::async_trait;
use contract::{
    AnswerId, BookId, CharRange, ConceptId, EventKind, Grade, JobId, Memory, Origin, PageIndex,
    QuestionId, Quote, Reading, Rect, Ruling, Scope, Timestamp,
};
use gateway_store::{
    Answer, Book, Claim, ContentHash, FileStore, Grader, InvalidContentHash, Job, JobState,
    JobStore, LibraryStore, NewJob, OUT_OF_TIME, PageText, PlacedQuestion, Question, QuestionState,
    Store, StoreError, StudyStore, Taken, TaskKind, Wanted, Work,
};
use pinned::{A, B, C, pinned, refusal, uuid};
use registry::{InvalidName, OptionId, Registry};

const HASH: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1eff";

struct Fake;

#[async_trait]
impl LibraryStore for Fake {
    async fn add_book(
        &self,
        _: &Scope,
        _: &Book,
        _: &[PageText],
        _: &[NewJob],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn books(&self, _: &Scope) -> Result<Vec<Book>, StoreError> {
        Ok(Vec::new())
    }

    async fn book(&self, _: &Scope, _: BookId) -> Result<Option<Book>, StoreError> {
        Ok(None)
    }

    async fn page(&self, _: &Scope, _: BookId, _: PageIndex) -> Result<PageText, StoreError> {
        Err(StoreError::NotFound)
    }

    async fn labels(&self, _: &Scope, _: BookId) -> Result<Vec<Option<String>>, StoreError> {
        Err(StoreError::NotFound)
    }

    async fn set_labels(
        &self,
        _: &Scope,
        _: BookId,
        _: &[Option<String>],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn unlabelled(&self) -> Result<Vec<(Scope, BookId)>, StoreError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl StudyStore for Fake {
    async fn add_questions(
        &self,
        _: &Scope,
        _: &[Question],
        _: &[NewJob],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn question(&self, _: &Scope, _: QuestionId) -> Result<Option<Question>, StoreError> {
        Ok(None)
    }

    async fn question_places(
        &self,
        _: &Scope,
        _: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError> {
        Ok(Vec::new())
    }

    async fn questions(&self, _: &Scope, _: BookId) -> Result<Vec<Question>, StoreError> {
        Ok(Vec::new())
    }

    async fn set_state(
        &self,
        _: &Scope,
        _: QuestionId,
        _: QuestionState,
    ) -> Result<(), StoreError> {
        Err(StoreError::NotFound)
    }

    async fn due(&self, _: &Scope, _: Timestamp, _: u32) -> Result<Vec<Question>, StoreError> {
        Ok(Vec::new())
    }

    async fn memory(&self, _: &Scope, _: QuestionId) -> Result<Option<Memory>, StoreError> {
        Ok(None)
    }

    async fn record_answer(
        &self,
        _: &Scope,
        _: &Answer,
        _: Option<Memory>,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn answers(&self, _: &Scope, _: QuestionId) -> Result<Vec<Answer>, StoreError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl FileStore for Fake {
    async fn put_file(&self, _: &Scope, _: &ContentHash, _: Arc<[u8]>) -> Result<(), StoreError> {
        Ok(())
    }

    async fn file(&self, _: &Scope, _: &ContentHash) -> Result<Arc<[u8]>, StoreError> {
        Err(StoreError::NotFound)
    }
}

#[async_trait]
impl JobStore for Fake {
    async fn add_jobs(&self, _: &Scope, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError> {
        Ok(jobs.iter().map(|job| job.id).collect())
    }

    async fn take(
        &self,
        _: &Wanted,
        _: Timestamp,
        _: Timestamp,
    ) -> Result<Option<Taken>, StoreError> {
        Ok(None)
    }

    async fn save_progress(&self, _: Claim, _: &str, _: Timestamp) -> Result<(), StoreError> {
        Err(StoreError::ClaimLost)
    }

    async fn finish(&self, _: Claim, _: &[NewJob]) -> Result<(), StoreError> {
        Ok(())
    }

    async fn fail(&self, _: Claim, _: &str, _: Timestamp) -> Result<(), StoreError> {
        Ok(())
    }

    async fn retry(&self, _: &Scope, _: JobId) -> Result<(), StoreError> {
        Ok(())
    }

    async fn jobs(&self, _: &Scope) -> Result<Vec<Job>, StoreError> {
        Ok(Vec::new())
    }
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the fake never waits"),
    }
}

fn scope_json() -> String {
    format!(r#"{{"tenant":"{A}","learner":"{B}"}}"#)
}

fn scope() -> Scope {
    serde_json::from_str(&scope_json()).expect("a scope")
}

fn use_library(store: &Arc<dyn LibraryStore>) {
    let books = ready(store.books(&scope())).expect("lists");
    assert!(books.is_empty());
}

fn use_study(store: &Arc<dyn StudyStore>) {
    let due = ready(store.due(&scope(), Timestamp::from_millis(0), 1)).expect("lists");
    assert!(due.is_empty());
}

fn use_jobs(store: &Arc<dyn JobStore>) {
    let claim = Claim {
        job: JobId::from_uuid(uuid(A)),
        turn: 1,
    };
    let lost = ready(store.save_progress(claim, "1", Timestamp::from_millis(0)));
    assert_eq!(lost, Err(StoreError::ClaimLost));
}

fn use_files(store: &Arc<dyn FileStore>) {
    let file = ready(store.file(&scope(), &hash()));
    assert_eq!(file, Err(StoreError::NotFound));
}

#[test]
fn each_trait_works_as_a_trait_object() {
    let library: Arc<dyn LibraryStore> = Arc::new(Fake);
    let study: Arc<dyn StudyStore> = Arc::new(Fake);
    let jobs: Arc<dyn JobStore> = Arc::new(Fake);
    use_library(&library);
    use_study(&study);
    use_jobs(&jobs);
    let files: Arc<dyn FileStore> = Arc::new(Fake);
    use_files(&files);
}

#[test]
fn a_registry_holds_a_store_and_hands_out_each_part() {
    let id: OptionId = "fake".parse().expect("a valid option id");
    let mut registry: Registry<dyn Store> = Registry::new();
    registry.plug(id.clone(), Arc::new(Fake)).expect("plugs");
    registry.choose(&id).expect("chooses");
    let (_, store) = registry.current().expect("has one");
    let library: Arc<dyn LibraryStore> = store.clone();
    let study: Arc<dyn StudyStore> = store.clone();
    let jobs: Arc<dyn JobStore> = store.clone();
    let files: Arc<dyn FileStore> = store;
    use_library(&library);
    use_study(&study);
    use_jobs(&jobs);
    use_files(&files);
}

#[test]
fn trait_objects_can_cross_threads() {
    fn shared<T: Send + Sync + ?Sized>() {}
    shared::<dyn LibraryStore>();
    shared::<dyn StudyStore>();
    shared::<dyn JobStore>();
    shared::<dyn FileStore>();
    shared::<dyn Store>();
}

fn hash() -> ContentHash {
    let mut bytes: [u8; 32] = std::array::from_fn(|index| u8::try_from(index).expect("below 32"));
    bytes[31] = 0xff;
    ContentHash::from_bytes(bytes)
}

#[test]
fn a_content_hash_is_64_small_hex_digits() {
    pinned(hash(), &format!("\"{HASH}\""));
    assert_eq!(hash().to_string(), HASH);
    assert_eq!(HASH.parse(), Ok(hash()));
    assert_eq!(hash().as_bytes()[31], 0xff);
}

#[test]
fn other_text_is_not_a_content_hash() {
    let upper = HASH.to_uppercase();
    let long = format!("{HASH}0");
    let signed = format!("+f{}", &HASH[2..]);
    let wide = format!("é{}", &HASH[2..]);
    for text in ["", &HASH[1..], &long, &upper, &signed, &wide] {
        let error = InvalidContentHash {
            text: text.to_owned(),
        };
        assert_eq!(text.parse::<ContentHash>(), Err(error.clone()));
        let json = serde_json::to_string(text).expect("serializes");
        assert!(refusal::<ContentHash>(&json).contains(&error.to_string()));
    }
}

#[test]
fn a_task_kind_is_a_checked_name() {
    let longest = "a".repeat(64);
    for name in ["write-questions", "ocr2", &longest] {
        let kind: TaskKind = name.parse().expect("a valid kind");
        assert_eq!((kind.as_str(), kind.to_string().as_str()), (name, name));
        pinned(kind, &format!("\"{name}\""));
    }
}

#[test]
fn other_text_is_not_a_task_kind() {
    let long = "a".repeat(65);
    for text in ["", "-a", "a-", "a--b", "A", "a_b", "a b", &long] {
        let error = InvalidName {
            text: text.to_owned(),
        };
        assert_eq!(text.parse::<TaskKind>(), Err(error.clone()));
        let json = serde_json::to_string(text).expect("serializes");
        assert!(refusal::<TaskKind>(&json).contains(&error.to_string()));
        let rule = "1 to 64 small letters, digits and single hyphens between them";
        assert!(error.to_string().ends_with(rule), "{error}");
    }
}

#[test]
fn a_book_and_a_page_are_pinned() {
    let book = Book {
        id: BookId::from_uuid(uuid(C)),
        title: "Dune".to_owned(),
        hash: hash(),
        added: Timestamp::from_millis(5),
    };
    let json = format!(r#"{{"id":"{C}","title":"Dune","hash":"{HASH}","added":5}}"#);
    pinned(book, &json);
    let page = PageText {
        page: PageIndex::new(2),
        text: "words".to_owned(),
    };
    pinned(page, r#"{"page":2,"text":"words"}"#);
}

fn quote() -> Quote {
    Quote {
        text: "hi".to_owned(),
        page: PageIndex::new(0),
        range: CharRange::new(0, 2).expect("valid range"),
        boxes: vec![Rect::new(0.0, 0.0, 0.5, 1.0).expect("valid rect")],
    }
}

#[test]
fn a_question_is_pinned() {
    let mut question = Question {
        id: QuestionId::from_uuid(uuid(A)),
        book: Some(BookId::from_uuid(uuid(C))),
        format: "free-recall".to_owned(),
        content: r#"{"ask":"?"}"#.to_owned(),
        origin: Origin::Book,
        quotes: vec![quote()],
        state: QuestionState::Draft,
    };
    let quote = concat!(
        r#"{"text":"hi","page":0,"range":{"start":0,"end":2},"#,
        r#""boxes":[{"left":0.0,"top":0.0,"right":0.5,"bottom":1.0}]}"#
    );
    let body = r#""format":"free-recall","content":"{\"ask\":\"?\"}","origin":"book""#;
    let json = format!(r#"{{"id":"{A}","book":"{C}",{body},"quotes":[{quote}],"state":"draft"}}"#);
    pinned(question.clone(), &json);
    question.book = None;
    question.quotes = Vec::new();
    let json = format!(r#"{{"id":"{A}","book":null,{body},"quotes":[],"state":"draft"}}"#);
    pinned(question, &json);
}

#[test]
fn question_states_and_graders_are_pinned() {
    pinned(QuestionState::Draft, r#""draft""#);
    pinned(QuestionState::Active, r#""active""#);
    pinned(QuestionState::Suspended, r#""suspended""#);
    pinned(QuestionState::Rejected, r#""rejected""#);
    pinned(Grader::Exact, r#""exact""#);
    pinned(Grader::Model, r#""model""#);
    pinned(Grader::Learner, r#""learner""#);
}

#[test]
fn an_answer_is_pinned() {
    let mut answer = Answer {
        id: AnswerId::from_uuid(uuid(A)),
        question: QuestionId::from_uuid(uuid(B)),
        concept: Some(ConceptId::from_uuid(uuid(C))),
        reply: "spice".to_owned(),
        grade: Grade::Good,
        grader: Grader::Exact,
        taken_ms: 1200,
        at: Timestamp::from_millis(7),
        reading: None,
    };
    let head = format!(r#""id":"{A}","question":"{B}""#);
    let tail = r#""reply":"spice","grade":"good","grader":"exact","taken_ms":1200,"at":7"#;
    pinned(
        answer.clone(),
        &format!(r#"{{{head},"concept":"{C}",{tail}}}"#),
    );
    answer.concept = None;
    pinned(
        answer.clone(),
        &format!(r#"{{{head},"concept":null,{tail}}}"#),
    );
    answer.reading = Some(Reading {
        ruling: Ruling::Partly,
        reason: "why".to_owned(),
    });
    let read = r#""reading":{"ruling":"partly","reason":"why"}"#;
    pinned(
        answer,
        &format!(r#"{{{head},"concept":null,{tail},{read}}}"#),
    );
}

fn event() -> Work {
    Work::Event(EventKind::BookAdded {
        book: BookId::from_uuid(uuid(C)),
    })
}

fn task() -> Work {
    Work::Task {
        kind: "write-questions".parse().expect("a valid kind"),
        input: r#"{"page":1}"#.to_owned(),
    }
}

fn event_json() -> String {
    format!(r#"{{"event":{{"book-added":{{"book":"{C}"}}}}}}"#)
}

const TASK_JSON: &str = r#"{"task":{"kind":"write-questions","input":"{\"page\":1}"}}"#;

#[test]
fn work_and_a_new_job_are_pinned() {
    pinned(event(), &event_json());
    pinned(task(), TASK_JSON);
    let job = NewJob {
        id: JobId::from_uuid(uuid(A)),
        key: "book-1".to_owned(),
        work: task(),
        ready: Timestamp::from_millis(9),
    };
    let json = format!(r#"{{"id":"{A}","key":"book-1","work":{TASK_JSON},"ready":9}}"#);
    pinned(job, &json);
}

#[test]
fn a_job_is_pinned() {
    let mut job = Job {
        id: JobId::from_uuid(uuid(A)),
        scope: scope(),
        key: "book-1".to_owned(),
        work: event(),
        ready: Timestamp::from_millis(9),
        state: JobState::Queued,
        attempts: 0,
        progress: None,
        error: None,
    };
    let scope = scope_json();
    let head = format!(
        r#""id":"{A}","scope":{scope},"key":"book-1","work":{},"ready":9"#,
        event_json()
    );
    let tail = r#""state":"queued","attempts":0,"progress":null,"error":null"#;
    pinned(job.clone(), &format!("{{{head},{tail}}}"));
    job.state = JobState::Failed;
    job.attempts = 3;
    job.progress = Some("2".to_owned());
    job.error = Some("no model".to_owned());
    let tail = r#""state":"failed","attempts":3,"progress":"2","error":"no model""#;
    pinned(job, &format!("{{{head},{tail}}}"));
}

#[test]
fn job_states_are_pinned() {
    pinned(JobState::Queued, r#""queued""#);
    pinned(JobState::Running, r#""running""#);
    pinned(JobState::Done, r#""done""#);
    pinned(JobState::Failed, r#""failed""#);
}

#[test]
fn every_database_words_a_job_out_of_time_alike() {
    assert_eq!(OUT_OF_TIME, "ran out of time three times");
}

#[test]
fn store_errors_say_what_happened() {
    let cases = [
        (StoreError::NotFound, "not found"),
        (StoreError::Duplicate, "already saved with other content"),
        (StoreError::Unavailable("disk full".to_owned()), "disk full"),
        (StoreError::Corrupt("bad row".to_owned()), "bad row"),
        (StoreError::ClaimLost, "claim"),
        (StoreError::TooNew { found: 3, known: 2 }, "version 3"),
    ];
    for (error, part) in cases {
        let error: Box<dyn std::error::Error> = Box::new(error);
        assert!(error.to_string().contains(part), "{error}");
    }
}
